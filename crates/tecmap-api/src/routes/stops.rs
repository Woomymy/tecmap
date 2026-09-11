use actix_web::{HttpResponse, Responder, get, web};
use chrono::{Local, Timelike};
use diesel::prelude::*;
use redis::{AsyncCommands, aio::ConnectionManager};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tecmap_common::DbPool;
use tecmap_db::{
    functions::{
        gtfs::{RealTimeVehicleVisit, get_next_stop_visits_from_db},
        postgis::{st_intersects, st_makeenvelope, st_x, st_y},
    },
    models::{Stop, StopLine, StopSummary},
    schema::stops,
    view_schema::stop_lines,
};
use tecmap_rt_ingestor::{enums::RedisKey, model::StopTimeUpdateDto};
use utoipa::{IntoParams, ToSchema};
use utoipa_actix_web::{scope, service_config::ServiceConfig};

use crate::{
    errors::{ApiError, ApiErrorResponse, DieselResultExt},
    model::{
        geojson::{
            GeoJsonFeature, GeoJsonFeatureCollection, PointGeoJsonFeature,
            PointGeoJsonFeatureCollection, PointGeometry,
        },
        stop::{StopPointProperties, StopsDetailsResponse},
        viewbox::Viewbox,
    },
};

#[derive(Deserialize, IntoParams)]
pub struct StopQuery {
    /// GTFS ID of the stop
    #[param(example = "H1ms290a")]
    pub stop_id: String,
}

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(
        scope::scope("/stops")
            .service(get_stops_count)
            .service(get_stops_in_viewbox)
            .service(get_stop_details)
            .service(get_next_busses),
    );
}

/// Get the next busses passing at a stop
#[utoipa::path(
    params(StopQuery),
    responses(
        (status = 200, description = "The list of next busses", body = Vec<RealTimeVehicleVisit>),
        (status = 500, description = "Internal error occurred", body = ApiErrorResponse)
    ),
    tag = "Stops"
)]
#[get("/next_busses")]
async fn get_next_busses(
    params: web::Query<StopQuery>,
    pool: web::Data<DbPool>,
    rd_conn: web::Data<ConnectionManager>,
) -> actix_web::Result<impl Responder> {
    let mut connection = rd_conn.get_ref().clone();

    let now = Local::now()
        .naive_local()
        .with_second(0)
        .unwrap_or(Local::now().naive_local());

    let mut seconds_from_midnight = now.num_seconds_from_midnight() as i32;

    // Because services date from yesterday
    if now.hour() < 4 {
        seconds_from_midnight += 24 * 60 * 60;
    }

    let top_delay: i32 = connection.get(RedisKey::RtTopDelay).await.unwrap_or(0);

    let mut static_next = web::block(move || -> Result<_, ApiError> {
        let start_ts = seconds_from_midnight - top_delay;
        // From now to service end
        let end_ts = if now.hour() < 4 {
            4 * 60 * 60
        } else {
            (24 * 60 * 60) + (4 * 60 * 60)
        };

        let mut conn = pool.get().map_err(ApiError::DbPool)?;
        Ok(
            get_next_stop_visits_from_db(&mut conn, &params.stop_id, now, start_ts, end_ts)
                .with_context("busses")?,
        )
    })
    .await??;

    if static_next.is_empty() {
        return Ok(HttpResponse::Ok().json(json!([])));
    }

    // Fetch real time data from REDIS
    let mut pipe = redis::pipe();

    for vehicle in &static_next {
        pipe.zrevrangebyscore(
            format!("rt:stop_times_updates:{}", vehicle.trip_id),
            vehicle.stop_sequence,
            "-inf",
        );
    }

    let result: Vec<Vec<String>> = pipe
        .query_async(&mut connection)
        .await
        .map_err(ApiError::RedisError)?;

    // Apply real time delays
    for (vehicle, rt_update) in static_next.iter_mut().zip(result) {
        if let Some(dto_json) = rt_update.first()
            && let Ok(stu) = serde_json::from_str::<StopTimeUpdateDto>(dto_json)
        {
            vehicle.real_time = true;
            vehicle.arrival_delay = stu.arrival_delay;
            vehicle.departure_delay = stu.departure_delay;
            vehicle.arrival_time += stu.arrival_delay;
            vehicle.departure_time += stu.departure_delay;
            vehicle.schedule_relationship = stu.schedule_relationship;
        }
    }

    // Finally sort by arrival time
    static_next.retain(|b| b.departure_time >= seconds_from_midnight);
    static_next.sort_by_key(|b| b.arrival_time);
    static_next.truncate(10);

    Ok(HttpResponse::Ok().json(static_next))
}

/// Get the detailed information about a stop
#[utoipa::path(
    params(StopQuery),
    responses(
        (status = 200, description = "Details of the stop", body = Vec<StopsDetailsResponse>),
        (status = 404, description = "Stop was not found", body = ApiErrorResponse),
        (status = 500, description = "Internal error occurred", body = ApiErrorResponse)
    ),
    tag = "Stops"
)]
#[get("/details")]
async fn get_stop_details(
    params: web::Query<StopQuery>,
    pool: web::Data<DbPool>,
) -> actix_web::Result<impl Responder> {
    let details = web::block(move || -> Result<StopsDetailsResponse, ApiError> {
        let mut connection = pool.get().map_err(ApiError::DbPool)?;

        let stop = stops::table
            .select(Stop::as_select())
            .filter(stops::id.eq(&params.stop_id))
            .get_result::<Stop>(&mut connection)
            .with_context("stop")?;

        let lines = stop_lines::table
            .select(StopLine::as_select())
            .filter(stop_lines::stop_id.eq(&params.stop_id))
            .load::<StopLine>(&mut connection)
            .with_context("stop")?;

        Ok(StopsDetailsResponse { stop, lines })
    })
    .await??;

    Ok(HttpResponse::Ok().json(details))
}

#[derive(Serialize, ToSchema)]
pub struct StopsCountResponse {
    /// Number of stops in the database
    #[schema(example = 42)]
    count: i64,
}

/// Get the number of stops in the database
#[utoipa::path(
    responses(
        (status = 200, description = "The stops count", body = StopsCountResponse),
        (status = 500, description = "An internal error occurred", body = ApiErrorResponse)
    ),
    tag = "Stops"
)]
#[get("/count")]
async fn get_stops_count(pool: web::Data<DbPool>) -> actix_web::Result<impl Responder> {
    let count = web::block(move || -> Result<i64, ApiError> {
        let mut connection = pool.get().map_err(ApiError::DbPool)?;
        tecmap_db::schema::stops::table
            .count()
            .get_result::<i64>(&mut connection)
            .map_err(ApiError::DbTransaction)
    })
    .await??;

    Ok(HttpResponse::Ok().json(StopsCountResponse { count }))
}

/// Get all the stops in a viewbox
#[utoipa::path(
    params(Viewbox),
    responses(
        (status = 200, description = "List of the stops in the viewbox", body = PointGeoJsonFeatureCollection<StopPointProperties>),
        (status = 404, description = "Stop was not found", body = ApiErrorResponse),
        (status = 500, description = "Internal error occurred", body = ApiErrorResponse)
    ),
    tag = "Stops"
)]
#[get("")]
async fn get_stops_in_viewbox(
    pool: web::Data<DbPool>,
    params: web::Query<Viewbox>,
) -> actix_web::Result<impl Responder> {
    if !params.fits_in(&Viewbox::belgium()) {
        return Err(ApiError::BadRequest("Viewbox too big").into());
    }

    let stops = web::block(move || -> Result<_, ApiError> {
        let mut connection = pool.get().map_err(ApiError::DbPool)?;
        let web::Query(Viewbox {
            min_lat,
            max_lat,
            min_lon,
            max_lon,
        }) = params;

        let envelope = st_makeenvelope(min_lon, min_lat, max_lon, max_lat, 4326);

        stops::table
            .select((stops::id, st_x(stops::geom), st_y(stops::geom)))
            .filter(
                stops::geom
                    .is_not_null()
                    .and(envelope.is_not_null())
                    .and(st_intersects(
                        envelope.assume_not_null(),
                        stops::geom.assume_not_null(),
                    )),
            )
            .order_by(stops::id)
            .load::<StopSummary>(&mut connection)
            .with_context("stops")
            .map_err(Into::into)
    })
    .await??;

    // GeoJSON points
    let features: Vec<PointGeoJsonFeature<StopPointProperties>> = stops
        .into_iter()
        .map(|s| {
            GeoJsonFeature::from_geom_props(
                PointGeometry::from((s.lon.unwrap_or(0.0), s.lat.unwrap_or(0.0))),
                StopPointProperties { id: s.id },
            )
        })
        .collect();

    Ok(HttpResponse::Ok().json(GeoJsonFeatureCollection::from(features)))
}
