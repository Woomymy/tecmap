use actix_web::{HttpResponse, get, web};
use redis::AsyncCommands;
use serde_json::json;
use tecmap_rt_ingestor::VehicleDto;

use crate::{errors::ApiError, model::viewbox::Viewbox};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(web::scope("/vehicles").service(at));
}

#[get("/at")]
pub async fn at(
    params: web::Query<Viewbox>,
    redis: web::Data<redis::aio::ConnectionManager>,
) -> actix_web::Result<HttpResponse> {
    let mut connection = redis.get_ref().clone();
    let Viewbox {
        min_lat,
        max_lat,
        min_lon,
        max_lon,
    } = params.into_inner();
    let center_lat = (max_lat + min_lat) / 2.0;
    let center_lon = (min_lon + max_lon) / 2.0;
    let lat_meters_per_degree = 111_280.0;
    let lon_meters_per_degree = 70_932.5;
    let vb_width = max_lat - min_lat;
    let vb_height = max_lon - min_lon;

    // Flat earth !
    let radius =
        (vb_width / 2.0 * lat_meters_per_degree).max(vb_height / 2.0 * lon_meters_per_degree);

    dbg!(center_lat, center_lon);

    let mut cmd: redis::Cmd = redis::cmd("GEOSEARCH");
    cmd.arg("rt:geo")
        .arg("FROMLONLAT")
        .arg(center_lon)
        .arg(center_lat)
        .arg("BYRADIUS")
        .arg(radius)
        .arg("M")
        .arg("ASC");

    // Returns trips ids
    let trips: Vec<String> = cmd
        .query_async(&mut connection)
        .await
        .map_err(ApiError::RedisError)?;

    if trips.len() == 0 {
        return Ok(HttpResponse::Ok().json(json!("[]")));
    }

    let raw_vehicles: Vec<Option<String>> = connection
        .mget(
            trips
                .iter()
                .map(|k| format!("rt:trip_vehicles:{k}"))
                .collect::<Vec<String>>(),
        )
        .await
        .map_err(ApiError::RedisError)?;

    dbg!(&raw_vehicles);

    let vehicles: Vec<VehicleDto> = raw_vehicles
        .into_iter()
        .flatten()
        .map(|s| serde_json::from_str(&s))
        .collect::<Result<_, _>>()
        .map_err(ApiError::SerdeError)?;

    let features: Vec<serde_json::Value> = vehicles
        .into_iter()
        .map(|v| {
            json!({
                "type": "Feature",
                "geometry": {
                    "type": "Point",
                    "coordinates": [v.pos_lon, v.pos_lat]
                },
                "properties": {
                    "id": v.vehicle_id,
                    "speed": v.speed,
                    "bearing": v.bearing,
                    "is_stopped": v.is_stopped,
                    "route_color": v.route_color,
                    "route_short_name": v.route_short_name
                }
            })
        }).collect();

    Ok(HttpResponse::Ok().json(json!({
        "type": "FeatureCollection",
        "features": features
    })))
}
