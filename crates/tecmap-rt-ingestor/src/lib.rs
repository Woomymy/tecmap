use std::{collections::HashMap, time::Duration};

use diesel::{
    RunQueryDsl,
    query_dsl::methods::{FindDsl, SelectDsl},
};
use prost::Message;
use redis::{AsyncCommands, RedisError, aio::ConnectionManager, geo::Coord};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tecmap_common::proto::{FeedMessage, vehicle_position::VehicleStopStatus};
use tecmap_db::schema::routes;
use tokio::sync::broadcast::Sender;

use crate::enums::IngestorMessage;

pub mod enums;

pub type DbPool = diesel::r2d2::Pool<diesel::r2d2::ConnectionManager<diesel::PgConnection>>;

pub async fn get_route_color_and_short_name(
    rd_connection: &mut ConnectionManager,
    db_connection: &mut diesel::PgConnection,
    route_id: &str,
) -> (String, String) {
    if let Ok(result) = rd_connection
        .hgetall(format!("static:route:{}", route_id))
        .await
    {
        let result: HashMap<String, String> = result;
        if let (Some(color), Some(short_name)) = (
            result.get("color").cloned(),
            result.get("short_name").cloned(),
        ) {
            return (color, short_name);
        }
    }

    match routes::table
        .select((routes::color, routes::short_name))
        .find(route_id)
        .get_result::<(Option<String>, String)>(db_connection)
    {
        Ok(data) => {
            let color = data.0.unwrap_or(String::from("#FFF"));
            let short_name = data.1;
            let keys = [("color", &color), ("short_name", &short_name)];

            let _ = rd_connection
                .hset_multiple::<String, &str, &String, String>(
                    format!("static:route:{}", route_id),
                    &keys,
                )
                .await;
            (color, short_name)
        }
        // Fallback color
        Err(_) => (String::from("#FFFFFF"), String::from("No")),
    }
}

#[derive(Serialize, Deserialize)]
pub struct VehicleDto {
    pub vehicle_id: String,
    pub pos_lat: f32,
    pub pos_lon: f32,
    pub speed: f32,
    pub bearing: f32,
    pub next_stop_id: Option<String>,
    pub next_stop_sequence: Option<u32>,
    pub is_stopped: bool,
    pub route_color: String,
    pub route_short_name: String,
}

pub async fn start_gtfs_rt_ingestor_worker(
    mut connection: ConnectionManager,
    dbpool: DbPool,
    msg_tx: Sender<IngestorMessage>,
    feed_url: String,
    feed_interval: u64,
) -> () {
    let mut fetch_errors: u8 = 0;
    let client = reqwest::Client::new();
    let mut interval = tokio::time::interval(Duration::from_secs(feed_interval));
    let mut db_connection = dbpool.get().unwrap();

    loop {
        interval.tick().await;

        let feed_bytes = match client.get(&feed_url).send().await {
            Ok(res) => match res.bytes().await {
                Ok(bytes) => bytes,
                Err(_) => {
                    fetch_errors += 1;
                    continue;
                }
            },
            Err(_) => {
                fetch_errors += 1;
                continue;
            }
        };

        let feed_message = match FeedMessage::decode(feed_bytes) {
            Ok(f) => f,
            Err(_) => {
                fetch_errors += 1;
                continue;
            }
        };

        let mut pipe = redis::pipe();

        let mut vehicles_updated = false;
        let mut new_vehicles: Vec<VehicleDto> = Vec::with_capacity(4096);
        for entity in feed_message.entity {
            if let Some(vehicle) = entity.vehicle {
                vehicles_updated = true;
                if let (Some(v_pos), Some(v_desc), Some(v_trip)) = (
                    vehicle.position.as_ref(),
                    vehicle.vehicle.as_ref(),
                    vehicle.trip.as_ref(),
                ) {
                    let status = vehicle.current_status();
                    let is_stopped = status == VehicleStopStatus::StoppedAt;
                    let (route_color, route_short_name) = get_route_color_and_short_name(
                        &mut connection,
                        &mut db_connection,
                        v_trip.route_id(),
                    )
                    .await;

                    let vehicle = VehicleDto {
                        vehicle_id: v_desc.id().to_string(),
                        pos_lat: v_pos.latitude,
                        pos_lon: v_pos.longitude,
                        speed: v_pos.speed(),
                        bearing: v_pos.bearing(),
                        next_stop_id: vehicle.stop_id,
                        next_stop_sequence: vehicle.current_stop_sequence,
                        is_stopped,
                        route_color,
                        route_short_name,
                    };
                    pipe.set_ex(
                        format!("rt:trip_vehicles:{}", v_trip.trip_id()),
                        serde_json::to_string(&vehicle).unwrap(),
                        60,
                    );
                    // Store an alias
                    pipe.set_ex(format!("rt:vehicle:{}", v_desc.id()), v_trip.trip_id(), 60);

                    pipe.geo_add(
                        "rt:geo",
                        (
                            Coord::lon_lat(v_pos.longitude, v_pos.latitude),
                            v_trip.trip_id(),
                        ),
                    );

                    new_vehicles.push(vehicle);
                }
            }

            //            if let Some(trip_update) = entity.trip_update {
            //                pipe.set_ex("tripupdate:", value, seconds)
            //                pipe.set("i", "i",);
            //            }
        }

        let _: Result<(), RedisError> = pipe.query_async(&mut connection).await;

        if vehicles_updated {
            let _ = msg_tx.send(IngestorMessage::VehiclePositionsUpdated);
        }
    }
}
