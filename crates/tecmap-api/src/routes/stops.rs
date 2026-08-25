use actix_web::{HttpResponse, Responder, get, web};
use chrono::Local;
use diesel::{prelude::*, sql_types::Double};
use serde_json::json;
use tecmap_db::{
    functions::get_next_busses_at_stop::{NextBussesAtStopResponse, get_next_busses_at_stop},
    models::{Stop, StopLine, StopSummary},
    schema::stops,
    view_schema::stop_lines,
};

use crate::{
    DbPool,
    errors::ApiError,
    model::{stop::StopsDetailsResponse, viewbox::Viewbox},
};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/stops")
            .service(get_stops_count)
            .service(get_stops_geojson)
            .service(get_stop_details)
            .service(get_next_busses),
    );
}

#[get("/next_busses/{stop_id}")]
async fn get_next_busses(
    path: web::Path<String>,
    pool: web::Data<DbPool>,
) -> actix_web::Result<impl Responder> {
    let stop_id = path.into_inner();
    let next = web::block(move || -> Result<Vec<NextBussesAtStopResponse>, ApiError> {
        let mut conn = pool.get().map_err(ApiError::DbPool)?;

        get_next_busses_at_stop(&mut conn, stop_id, Local::now().naive_local(), 10)
            .map_err(ApiError::DbTransaction)
    })
    .await??;

    Ok(HttpResponse::Ok().json(json!(next)))
}

#[get("/details/{stop_id}")]
async fn get_stop_details(
    path: web::Path<String>,
    pool: web::Data<DbPool>,
) -> actix_web::Result<impl Responder> {
    let stop_id = path.into_inner();
    let details = web::block(move || -> Result<StopsDetailsResponse, ApiError> {
        let mut connection = pool.get().map_err(ApiError::DbPool)?;

        let stop = stops::table
            .select(Stop::as_select())
            .filter(stops::id.eq(&stop_id))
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
            .filter(stop_lines::stop_id.eq(&stop_id))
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

#[get("/geojson")]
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
