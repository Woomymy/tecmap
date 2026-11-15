use std::time::Duration;

use chrono::Local;
use prost::Message;
use redis::{AsyncCommands, RedisError, aio::ConnectionManager, geo::Coord};
use tecmap_common::{
    DbPool,
    proto::{FeedMessage, vehicle_position::VehicleStopStatus},
};
use tokio::sync::broadcast::Sender;
use tracing::error;

use crate::enums::{IngestorMessage, RedisKey};

pub mod enums;
pub mod model;
pub mod util;

use model::{StopTimeUpdateDto, TripPointData, TripUpdateData, VehicleDto};
use util::get_route_details;

pub const VEHICLE_TTL: u64 = 60;

/// Start the GTFS-RT Ingestor thread
///
/// This thread fetches GTFS-RT from LETEC and stores it in the redis cache
///
/// # Panics
/// - A fatal error makes the thread crash
#[allow(clippy::too_many_lines)]
pub async fn start_gtfs_rt_ingestor_worker(
    mut connection: ConnectionManager,
    dbpool: DbPool,
    msg_tx: Sender<IngestorMessage>,
    feed_url: String,
    feed_interval: u64,
) -> () {
    let client = reqwest::Client::new();
    let mut interval = tokio::time::interval(Duration::from_secs(feed_interval));
    let mut db_connection = dbpool.get().unwrap();

    loop {
        interval.tick().await;

        let feed_bytes = match client.get(&feed_url).send().await {
            Ok(res) => match res.bytes().await {
                Ok(bytes) => bytes,
                Err(e) => {
                    error!("Feed {feed_url} fetch error: {e}");
                    continue;
                }
            },
            Err(e) => {
                error!("Feed {feed_url} fetch error: {e}");
                continue;
            }
        };

        let feed_message = match FeedMessage::decode(feed_bytes) {
            Ok(f) => f,
            Err(e) => {
                error!("Feed {feed_url} decode error: {e}");
                continue;
            }
        };

        let mut pipe = redis::pipe();

        let mut vehicles_updated = false;
        let now = Local::now()
            .naive_local()
            .and_utc()
            .timestamp()
            .cast_unsigned();

        let mut trips_updated = false;
        let mut trip_top_delay = 0;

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

                    let TripPointData {
                        color: route_color,
                        text_color: route_text_color,
                        short_name: route_short_name,
                        r#type: route_type,
                    } = get_route_details(&mut connection, &mut db_connection, v_trip.route_id())
                        .await;

                    let vehicle = VehicleDto {
                        trip_id: v_trip.trip_id().to_string(),
                        vehicle_id: v_desc.id().to_string(),
                        pos_lat: f64::from(v_pos.latitude),
                        pos_lon: f64::from(v_pos.longitude),
                        speed: v_pos.speed(),
                        bearing: v_pos.bearing(),
                        next_stop_id: vehicle.stop_id,
                        next_stop_sequence: vehicle.current_stop_sequence,
                        is_stopped,
                        route_color,
                        route_text_color,
                        route_short_name,
                        route_type,
                    };

                    // Store the tripdata for the vehicle
                    pipe.set_ex(
                        RedisKey::RtTripVehicle(v_trip.trip_id()),
                        serde_json::to_string(&vehicle).unwrap(),
                        VEHICLE_TTL,
                    );

                    // Store an alias
                    pipe.set_ex(
                        RedisKey::RtVehicleTrip(v_desc.id()),
                        v_trip.trip_id(),
                        VEHICLE_TTL,
                    );

                    // Store geo and a score for expire
                    pipe.geo_add(
                        RedisKey::RtGeoIndex,
                        (
                            Coord::lon_lat(v_pos.longitude, v_pos.latitude),
                            v_trip.trip_id(),
                        ),
                    );
                    pipe.zadd(RedisKey::RtGeoIndexExpire, v_trip.trip_id(), now);
                }
            }

            if let Some(trip_update) = entity.trip_update {
                trips_updated = true;

                let trip_id = trip_update.trip.trip_id();
                let trip_update_key = RedisKey::RtTripUpdates(trip_id);

                // Store the trip update data in redis
                let update_data = TripUpdateData {
                    start_time: trip_update.trip.start_time(),
                    start_date: trip_update.trip.start_date(),
                    schedule_relationship: trip_update.trip.schedule_relationship().into(),
                };

                pipe.hset_multiple(&trip_update_key, &update_data.to_redis_pairs());
                pipe.expire(&trip_update_key, 300);

                let stop_times_key = RedisKey::RtStopTimesUpdates(trip_id);

                for stu in &trip_update.stop_time_update {
                    let Some(stop_id) = &stu.stop_id else {
                        continue;
                    };
                    let arr_delay = stu.arrival.map_or(0, |d| d.delay());
                    let dep_delay = stu.departure.map_or(arr_delay, |d| d.delay());
                    let stop_sequence = stu.stop_sequence().cast_signed();

                    trip_top_delay = trip_top_delay.max(dep_delay);

                    let dto = StopTimeUpdateDto {
                        stop_id: stop_id.clone(),
                        stop_sequence,
                        arrival_delay: arr_delay,
                        departure_delay: dep_delay,
                        schedule_relationship: stu.schedule_relationship().into(),
                    };

                    if let Ok(json) = serde_json::to_string(&dto) {
                        pipe.zrembyscore(&stop_times_key, stop_sequence, stop_sequence);
                        pipe.zadd(&stop_times_key, json, stop_sequence);
                    }

                    // Expire after 5 minutes
                    pipe.expire(&stop_times_key, 300);
                }
            }
        }

        if trips_updated {
            pipe.set_ex(RedisKey::RtTopDelay, trip_top_delay, 60);
        }

        let _: Result<(), RedisError> = pipe.query_async(&mut connection).await;

        if vehicles_updated {
            let _ = msg_tx.send(IngestorMessage::VehiclePositionsUpdated);
            let expire_range = now - VEHICLE_TTL;

            // Expire old rt:geo keys
            if let Ok(expired_ids) = connection
                .zrangebyscore::<_, _, _, Vec<String>>(
                    RedisKey::RtGeoIndexExpire,
                    "-inf",
                    expire_range,
                )
                .await
                && !expired_ids.is_empty()
            {
                let mut pipe = redis::pipe();
                pipe.zrem("rt:geo", &expired_ids);
                pipe.zrem("rt:geo:expire", &expired_ids);
                let _ = pipe.query_async::<()>(&mut connection).await;
            }
        }
    }
}
