use std::collections::HashMap;

use actix_web::{HttpResponse, Responder, get, web};
use diesel::{prelude::*, sql_types::Text};
use redis::AsyncCommands;
use serde::{Deserialize, Serialize};
use tecmap_common::DbPool;
use tecmap_db::{
    models::{Stop, StopTime},
    schema::{stop_times, stops},
};
use tecmap_rt_ingestor::{enums::RedisKey, model::StopTimeUpdateDto};

use crate::errors::ApiError;

#[derive(Deserialize)]
pub struct TripQuery {
    pub trip_id: String,
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/trips")
            .service(get_geojson_by_trip_id)
            .service(get_stops_by_trip_id),
    );
}

#[derive(Serialize)]
pub struct RealtimeStopDto {
    pub stop_info: Stop,
    #[serde(flatten)]
    pub stop_time: StopTime,
    pub arrival_delay: i32,
    pub departure_delay: i32,
    pub real_time: bool,
    pub schedule_relationship: String,
}

#[get("/stops")]
async fn get_stops_by_trip_id(
    params: web::Query<TripQuery>,
    pool: web::Data<DbPool>,
    redis: web::Data<redis::aio::ConnectionManager>,
) -> actix_web::Result<impl Responder> {
    let mut rd_connection = redis.get_ref().clone();
    let trip_id = params.trip_id.clone();

    let static_stops = web::block(move || {
        let mut connection = pool.get().map_err(ApiError::DbPool)?;

        stop_times::table
            .inner_join(stops::table)
            .filter(stop_times::trip_id.eq(&params.trip_id))
            .select((StopTime::as_select(), Stop::as_select()))
            .order(stop_times::stop_sequence.asc())
            .load::<(StopTime, Stop)>(&mut connection)
            .map_err(ApiError::DbTransaction)
    })
    .await??;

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
            let mut schedule_relationship = String::from("SCHEDULED");
            if let Some(data) = trip_time_updates.get(&stop_time.stop_sequence) {
                schedule_relationship = data.schedule_relationship.clone();
                if schedule_relationship != "SKIPPED" && schedule_relationship != "NO_DATA" {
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

#[get("/shape")]
async fn get_geojson_by_trip_id(
    params: web::Query<TripQuery>,
    pool: web::Data<DbPool>,
) -> actix_web::Result<impl Responder> {
    let geojson = web::block(move || {
        let mut connection = pool.get().map_err(ApiError::DbPool)?;

        diesel::sql_query(
            r#"
            SELECT St_AsGeoJSON(feature.*, geom_column => 'line_geom') as geom_str
            FROM (
                SELECT sl.*, r.color AS route_color
                FROM trips AS t
                JOIN shapes_lines AS sl ON sl.id = t.shape_id
                JOIN routes AS r ON r.id = t.route_id
                WHERE t.id = $1
            ) AS feature;
            "#,
        )
        .bind::<Text, _>(&params.trip_id)
        .get_result::<ShapeGeomResult>(&mut connection)
        .map_err(ApiError::DbTransaction)
    })
    .await??;

    Ok(HttpResponse::Ok()
        .content_type("application/json")
        .body(geojson.geom_str))
}
