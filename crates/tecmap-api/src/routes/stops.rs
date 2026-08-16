use actix_web::{HttpResponse, Responder, get, web};
use diesel::{prelude::*, sql_types::Double};
use serde_json::json;

use crate::{DbPool, errors::ApiError, model::{stop::StopSummaryDto, viewbox::Viewbox}};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/stops")
            .service(get_stops_count)
            .service(get_stops_geojson)
    );
}

#[get("/count")]
async fn get_stops_count(
    pool: web::Data<DbPool>
) -> actix_web::Result<impl Responder> {
    let count = web::block(move || -> Result<i64, ApiError> {
        let mut connection = pool.get().map_err(ApiError::DbPool)?;
        tecmap_db::schema::stops::table.count()
            .get_result::<i64>(&mut connection)
            .map_err(ApiError::DbTransaction)
    })
    .await??;

    Ok(
        HttpResponse::Ok().json(json!({
            "count": count
        }))
    )
}

#[get("/geojson")]
async fn get_stops_geojson(
    pool: web::Data<DbPool>,
    params: web::Query<Viewbox>
) -> actix_web::Result<impl Responder> {
    let stops = web::block(move || {
        let mut connection = pool.get().map_err(ApiError::DbPool)?;

        diesel::sql_query(
            r#"
            SELECT id, name, ST_X(geom::geometry) AS lon, ST_Y(geom::geometry) AS lat
            FROM stops
            WHERE geom && ST_MakeEnvelope($1, $2, $3, $4, 4326)
            ORDER BY id
            "#
        )
        .bind::<Double, _>(params.min_lon)
        .bind::<Double, _>(params.min_lat)
        .bind::<Double, _>(params.max_lon)
        .bind::<Double, _>(params.max_lat)
        .load::<StopSummaryDto>(&mut connection)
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
                    "id": s.id,
                    "name": s.name
                }
            })
        })
        .collect();

    Ok(HttpResponse::Ok().json(json!({
        "type": "FeatureCollection",
        "features": features
    })))
}
