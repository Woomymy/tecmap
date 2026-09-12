use std::collections::HashMap;

use actix_web::{HttpResponse, Responder, get, web};
use diesel::{prelude::*, sql_types::Text};
use redis::AsyncCommands;
use serde::{Deserialize, Serialize};
use tecmap_common::DbPool;
use tecmap_db::{
    enums::StopScheduleRelationship,
    models::{Stop, StopTime},
    schema::{stop_times, stops},
};
use tecmap_rt_ingestor::{enums::RedisKey, model::StopTimeUpdateDto};
use utoipa::{IntoParams, ToSchema};
use utoipa_actix_web::{scope, service_config::ServiceConfig};

use crate::{
    errors::{ApiError, ApiErrorResponse, DieselResultExt},
    model::geojson::LineStringGeoJsonFeatureCollection,
};

#[derive(Deserialize, IntoParams)]
pub struct TripQuery {
    /// The id of the trip
    #[param(example = "56028209-C2026-choi-Sem-N-3-12")]
    pub trip_id: String,
}

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(
        scope::scope("/trips")
            .service(get_trip_shape)
            .service(get_stops_by_trip_id),
    );
}

// Informations about a trip stop
#[derive(Serialize, ToSchema)]
pub struct RealtimeStopDto {
    /// Informations about the stop
    pub stop_info: Stop,
    #[serde(flatten)]
    pub stop_time: StopTime,
    /// The arrival delay (if applicable)
    #[schema(example = 360)]
    pub arrival_delay: i32,
    /// The arrival delay (if applicable)
    #[schema(example = 0)]
    pub departure_delay: i32,
    /// True if the data comes from a realtime source
    pub real_time: bool,
    /// The GTFS schedule relationship (from the GTFS-RT feed)
    pub schedule_relationship: StopScheduleRelationship,
}

/// Get all stops for a specified trip id
#[utoipa::path(
    params(TripQuery),
    responses(
        (status = 200, description = "The list of stops", body = Vec<RealtimeStopDto>),
        (status = 404, description = "Trip not found", body = ApiErrorResponse),
        (status = 500, description = "An internal error occurred", body = ApiErrorResponse)
    ),
    tag = "Trips"
)]
#[get("/stops")]
async fn get_stops_by_trip_id(
    params: web::Query<TripQuery>,
    pool: web::Data<DbPool>,
    redis: web::Data<redis::aio::ConnectionManager>,
) -> actix_web::Result<impl Responder> {
    let mut rd_connection = redis.get_ref().clone();
    let trip_id = params.trip_id.clone();

    let static_stops = web::block(move || -> Result<_, ApiError> {
        let mut connection = pool.get().map_err(ApiError::DbPool)?;

        Ok(stop_times::table
            .inner_join(stops::table)
            .filter(stop_times::trip_id.eq(&params.trip_id))
            .select((StopTime::as_select(), Stop::as_select()))
            .order(stop_times::stop_sequence.asc())
            .load::<(StopTime, Stop)>(&mut connection)
            .with_context("trip")?)
    })
    .await??;

    if static_stops.is_empty() {
        return Err(ApiError::NotFound("trip").into());
    }

    let trip_time_updates = rd_connection
        .zrange::<_, Vec<String>>(RedisKey::RtStopTimesUpdates(&trip_id), 0, -1)
        .await
        .map_err(ApiError::RedisError)?
        .iter()
        .map(|s| {
            let u: StopTimeUpdateDto =
                serde_json::from_str(s.as_str()).map_err(ApiError::SerdeError)?;

            Ok((u.stop_sequence, u))
        })
        .collect::<Result<HashMap<i32, StopTimeUpdateDto>, ApiError>>()?;

    let mut departure_delay = 0;
    let mut arrival_delay = 0;
    let mut is_realtime = false;

    let realtime_data: Vec<RealtimeStopDto> = static_stops
        .iter()
        .map(|(stop_time, stop)| {
            // Schedule relationship should not be propagataed
            let mut schedule_relationship = StopScheduleRelationship::Scheduled;
            if let Some(data) = trip_time_updates.get(&stop_time.stop_sequence) {
                schedule_relationship = data.schedule_relationship;
                if schedule_relationship != StopScheduleRelationship::Skipped
                    && schedule_relationship != StopScheduleRelationship::NoData
                {
                    departure_delay = data.departure_delay;
                    arrival_delay = data.arrival_delay;
                }
                is_realtime = true;
            }

            let st = StopTime {
                arrival_time: stop_time.arrival_time + arrival_delay,
                departure_time: stop_time.departure_time + departure_delay,
                ..stop_time.clone()
            };

            RealtimeStopDto {
                stop_time: st,
                stop_info: stop.clone(),
                arrival_delay,
                departure_delay,
                real_time: is_realtime,
                schedule_relationship,
            }
        })
        .collect();

    Ok(HttpResponse::Ok().json(realtime_data))
}

#[derive(QueryableByName)]
pub struct ShapeGeomResult {
    #[diesel(sql_type = Text)]
    pub geom_str: String,
}

/// Properties (color, id) of a GTFS shape
#[derive(Serialize, ToSchema)]
pub struct ShapeProperties {
    /// The GTFS id of the shape
    #[schema(example = "L00340014")]
    pub id: String,
    /// The color of the shape (from route color)
    #[schema(example = "ff00ff")]
    pub route_color: String,
}

/// Gets the shape for a trip
#[utoipa::path(
    params(TripQuery),
    responses(
        (status = 200, description = "The GeoJSON of the shape", body = LineStringGeoJsonFeatureCollection<ShapeProperties>),
        (status = 404, description = "Shape / trip not found", body = ApiErrorResponse),
        (status = 500, description = "An unexpected error occurred", body = ApiErrorResponse)
    ),
    tag = "Trips"
)]
#[get("/shape")]
async fn get_trip_shape(
    params: web::Query<TripQuery>,
    pool: web::Data<DbPool>,
) -> actix_web::Result<impl Responder> {
    let geojson = web::block(move || -> Result<_, ApiError> {
        let mut connection = pool.get().map_err(ApiError::DbPool)?;

        Ok(diesel::sql_query(
            r"
            SELECT St_AsGeoJSON(feature.*, geom_column => 'line_geom') as geom_str
            FROM (
                SELECT sl.*, r.color AS route_color
                FROM trips AS t
                JOIN shapes_lines AS sl ON sl.id = t.shape_id
                JOIN routes AS r ON r.id = t.route_id
                WHERE t.id = $1
            ) AS feature;
            ",
        )
        .bind::<Text, _>(&params.trip_id)
        .get_result::<ShapeGeomResult>(&mut connection)
        .with_context("shape")?)
    })
    .await??;

    Ok(HttpResponse::Ok()
        .content_type("application/json")
        .body(geojson.geom_str))
}
