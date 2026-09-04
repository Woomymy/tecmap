use std::collections::HashMap;

use actix_web::{HttpResponse, Responder, get, web};
use chrono::{Local, Timelike};
use diesel::{prelude::*, sql_types::Double};
use redis::{AsyncCommands, aio::ConnectionManager};
use serde::Deserialize;
use serde_json::json;
use tecmap_db::{
    functions::get_next_busses_at_stop::{
        NextBussesAtStopData, NextBussesAtStopResponse, get_next_busses_at_stop,
    },
    models::{Stop, StopLine, StopSummary},
    schema::stops,
    view_schema::stop_lines,
};
use tecmap_rt_ingestor::model::{StopTimeUpdateDto, TripUpdateDto};
use tracing::span::Id;

use crate::{
    DbPool,
    errors::ApiError,
    model::{stop::StopsDetailsResponse, viewbox::Viewbox},
};

#[derive(Deserialize)]
pub struct StopQuery {
    pub stop_id: String,
}


pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/stops")
            .service(get_stops_count)
            .service(get_stops_geojson)
            .service(get_stop_details)
            .service(get_next_busses),
    );
}

#[get("/next_busses")]
async fn get_next_busses(
    params: web::Query<StopQuery>,
    pool: web::Data<DbPool>,
    rd_conn: web::Data<ConnectionManager>,
) -> actix_web::Result<impl Responder> {
    let mut static_next = web::block(move || -> Result<Vec<NextBussesAtStopData>, ApiError> {
        let mut conn = pool.get().map_err(ApiError::DbPool)?;

        get_next_busses_at_stop(&mut conn, &params.stop_id, Local::now().naive_local(), 10)
            .map_err(ApiError::DbTransaction)
    })
    .await??;

    if static_next.is_empty() {
        return Ok(HttpResponse::Ok().json(json!([])));
    }

    // Fetch real time data from REDIS
    let mut connection = rd_conn.get_ref().clone();
    let mut pipe = redis::pipe();

    for vehicle in &static_next {
        pipe.zrevrangebyscore(
            format!("rt:stop_times_updates:{}", vehicle.data.trip_id),
            vehicle.data.stop_sequence,
            "-inf"
        );
    }

    let result: Vec<Vec<String>> = pipe
        .query_async(&mut connection)
        .await
        .map_err(ApiError::RedisError)?;

    // Apply real time delays
    for (vehicle, rt_update) in static_next.iter_mut().zip(result) {
        if let Some(dto_json) = rt_update.first() {
            if let Ok(stu) = serde_json::from_str::<StopTimeUpdateDto>(dto_json) {
                vehicle.real_time = true;
                vehicle.data.arrival_delay = stu.arrival_delay;
                vehicle.data.departure_delay = stu.departure_delay;
                vehicle.data.arrival_time += stu.arrival_delay;
                vehicle.data.departure_time += stu.departure_delay;
                vehicle.data.schedule_relation = stu.schedule_relationship;
            }
        }
    }

    // Finally sort by arrival time
    static_next.sort_by_key(|b| b.data.arrival_time);
    Ok(HttpResponse::Ok().json(json!(static_next)))
}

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
            .map_err(|e| {
                if e == diesel::NotFound {
                    ApiError::NotFound("stop")
                } else {
                    ApiError::DbTransaction(e)
                }
            })?;

        let lines = stop_lines::table
            .select(StopLine::as_select())
            .filter(stop_lines::stop_id.eq(&params.stop_id))
            .load::<StopLine>(&mut connection)
            .map_err(|e| {
                if e == diesel::NotFound {
                    ApiError::NotFound("stop")
                } else {
                    ApiError::DbTransaction(e)
                }
            })?;

        Ok(StopsDetailsResponse { stop, lines })
    })
    .await??;

    Ok(HttpResponse::Ok().json(json!(details)))
}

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

    Ok(HttpResponse::Ok().json(json!({
        "count": count
    })))
}

#[get("")]
async fn get_stops_geojson(
    pool: web::Data<DbPool>,
    params: web::Query<Viewbox>,
) -> actix_web::Result<impl Responder> {
    let stops = web::block(move || {
        let mut connection = pool.get().map_err(ApiError::DbPool)?;

        diesel::sql_query(
            r#"
            SELECT id, ST_X(geom::geometry) AS lon, ST_Y(geom::geometry) AS lat
            FROM stops
            WHERE geom && ST_MakeEnvelope($1, $2, $3, $4, 4326)
            ORDER BY id
            "#,
        )
        .bind::<Double, _>(params.min_lon)
        .bind::<Double, _>(params.min_lat)
        .bind::<Double, _>(params.max_lon)
        .bind::<Double, _>(params.max_lat)
        .load::<StopSummary>(&mut connection)
        .map_err(ApiError::DbTransaction)
    })
    .await??;

    // GeoJSON points
    let features: Vec<serde_json::Value> = stops
        .into_iter()
        .map(|s| {
            json!({
                "type": "Feature",
                "geometry": {
                    "type": "Point",
                    "coordinates": [s.lon, s.lat]
                },
                "properties": {
                    "id": s.id
                }
            })
        })
        .collect();

    Ok(HttpResponse::Ok().json(json!({
        "type": "FeatureCollection",
        "features": features
    })))
}
