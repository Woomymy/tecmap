use redis::{AsyncTypedCommands, aio::ConnectionManager};
use serde::Serialize;
use tecmap_db::enums::RouteType;
use tecmap_rt_ingestor::{enums::RedisKey, model::VehicleDto};
use utoipa::ToSchema;

use crate::{
    errors::ApiError,
    model::{
        geojson::{
            GeoJsonFeature, GeoJsonFeatureCollection, PointGeoJsonFeature,
            PointGeoJsonFeatureCollection, PointGeometry,
        },
        viewbox::Viewbox,
    },
};

/// Vehicle Properties
#[derive(Serialize, ToSchema)]
pub struct VehiclePointProperties {
    /// The ID of the vehicle
    #[schema(example = "7403")]
    pub id: String,
    /// Current speed of the vehicle in km/h
    #[schema(example = 30.0)]
    pub speed: f32,
    /// Bearing of the vehicle (orientation from north)
    #[schema(example = 90.0)]
    pub bearing: f32,
    /// True if the vehicle is stopped
    pub is_stopped: bool,
    /// The color of the route
    #[schema(example = "ff00ff")]
    pub route_color: String,
    /// The text color used to write on the route color
    #[schema(example = "000000")]
    pub route_text_color: String,
    /// The short name of the route
    #[schema(example = "365a")]
    pub route_short_name: String,
    /// Type of route (tram, bus, metro, ...)
    #[schema(example = RouteType::Bus)]
    pub route_type: RouteType,
    /// The current GTFS trip id the vehicle
    #[schema(example = "56028209-C2026-choi-Sem-N-3-12")]
    pub trip_id: String,
    /// The current stop sequence of the vehicle
    #[schema(example = 2)]
    pub next_stop: Option<u32>,
    /// The current latitude of the vehicle
    pub lat: f64,
    /// The current longitude of the vehicle
    pub lon: f64,
}

/// Fetches all the vehicles in viewbox from Redis
///
/// # Errors
///
/// - Redis connection errors
/// - Serde deserialization errors
pub async fn fetch_vehicles_in_viewbox(
    connection: &mut ConnectionManager,
    viewbox: &Viewbox,
) -> Result<PointGeoJsonFeatureCollection<VehiclePointProperties>, ApiError> {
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
        return Ok(GeoJsonFeatureCollection::from(vec![]));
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

    let features: Vec<PointGeoJsonFeature<VehiclePointProperties>> = vehicles
        .into_iter()
        .map(|v| {
            GeoJsonFeature::from_geom_props(
                PointGeometry::from((v.pos_lon, v.pos_lat)),
                VehiclePointProperties {
                    id: v.vehicle_id,
                    speed: v.speed,
                    bearing: v.bearing,
                    is_stopped: v.is_stopped,
                    route_color: v.route_color,
                    route_text_color: v.route_text_color,
                    route_short_name: v.route_short_name,
                    route_type: v.route_type,
                    trip_id: v.trip_id,
                    next_stop: v.next_stop_sequence,
                    lat: v.pos_lat,
                    lon: v.pos_lon,
                },
            )
        })
        .collect();

    Ok(PointGeoJsonFeatureCollection::from(features))
}
