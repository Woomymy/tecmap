use redis::{AsyncTypedCommands, aio::ConnectionManager};
use serde_json::json;
use tecmap_rt_ingestor::{enums::RedisKey, model::VehicleDto};

use crate::{errors::ApiError, model::viewbox::Viewbox};

pub async fn fetch_vehicles_in_viewbox(
    connection: &mut ConnectionManager,
    viewbox: &Viewbox,
) -> Result<serde_json::Value, ApiError> {
    let Viewbox {
        min_lat,
        max_lat,
        min_lon,
        max_lon,
    } = viewbox;

    let center_lat = (max_lat + min_lat) / 2.0;
    let center_lon = (min_lon + max_lon) / 2.0;
    let lat_meters_per_degree = 111_280.0;
    let lon_meters_per_degree = 70_932.5;
    let vb_width = max_lat - min_lat;
    let vb_height = max_lon - min_lon;

    // Flat earth !
    let radius =
        (vb_width / 2.0 * lat_meters_per_degree).max(vb_height / 2.0 * lon_meters_per_degree);

    let mut cmd: redis::Cmd = redis::cmd("GEOSEARCH");
    cmd.arg(RedisKey::RtGeoIndex)
        .arg("FROMLONLAT")
        .arg(center_lon)
        .arg(center_lat)
        .arg("BYRADIUS")
        .arg(radius)
        .arg("M")
        .arg("ASC");

    // Returns trips ids
    let trips: Vec<String> = cmd
        .query_async(connection)
        .await
        .map_err(ApiError::RedisError)?;

    if trips.is_empty() {
        return Ok(json!([]));
    }

    let raw_vehicles: Vec<Option<String>> = connection
        .mget(
            trips
                .iter()
                .map(|k| RedisKey::RtTripVehicle(k))
                .collect::<Vec<RedisKey>>(),
        )
        .await
        .map_err(ApiError::RedisError)?;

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
                    "route_short_name": v.route_short_name,
                    "trip_id": v.trip_id,
                    "next_stop": v.next_stop_sequence
                }
            })
        })
        .collect();

    Ok(json!({
        "type": "FeatureCollection",
        "features": features
    }))
}
