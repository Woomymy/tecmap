use diesel::QueryDsl;
use redis::{AsyncCommands, aio::ConnectionManager};
use tecmap_db::{
    enums::RouteType,
    schema::{routes, stop_times},
};

use crate::{
    enums::{IngestorError, RedisKey},
    model::TripPointData,
};
use diesel::prelude::*;

pub async fn get_route_details(
    rd_connection: &mut ConnectionManager,
    db_connection: &mut diesel::PgConnection,
    route_id: &str,
) -> TripPointData {
    if let Ok(result) = rd_connection
        .hgetall::<_, TripPointData>(RedisKey::StaticRoutePoint(route_id))
        .await
    {
        return result;
    }

    match routes::table
        .select((
            routes::color,
            routes::text_color,
            routes::short_name,
            routes::type_,
        ))
        .find(route_id)
        .get_result::<(Option<String>, Option<String>, String, RouteType)>(db_connection)
    {
        Ok(data) => {
            let keys = TripPointData::new(data.2, data.0, data.1, data.3);
            let cache_key = RedisKey::StaticRoutePoint(route_id);
            let mut pipe = redis::pipe();
            pipe.hset_multiple(&cache_key, &keys.to_redis_pairs())
                .expire(&cache_key, 24 * 60 * 60);

            let _ = pipe.query_async::<()>(rd_connection).await;

            keys
        }
        // Fallback color
        Err(_) => TripPointData::default(),
    }
}

/// Gets the scheduled departure time of a trip ID
///
/// # Errors
///
/// - Trip not found in database
///
pub async fn get_scheduled_departure_time(
    rd_connection: &mut ConnectionManager,
    db_connection: &mut diesel::PgConnection,
    trip_id: &str,
    stop_sequence: u32,
) -> Result<i32, IngestorError> {
    let redis_key = RedisKey::StaticDepartureTime(trip_id, stop_sequence);

    // Key found in cache
    if let Ok(result) = rd_connection.get::<_, i32>(&redis_key).await {
        return Ok(result);
    }

    let time = stop_times::table
        .select(stop_times::departure_time)
        .filter(stop_times::trip_id.eq(trip_id))
        .filter(stop_times::stop_sequence.eq(stop_sequence.cast_signed()))
        .first::<i32>(db_connection)?;

    // Cache the reponse
    let _ = rd_connection
        .set_ex::<_, _, ()>(&redis_key, time, 3600)
        .await;

    Ok(time)
}

/// Gets the scheduled arrival time of a trip ID
///
/// # Errors
///
/// - Trip not found in database
///
pub async fn get_scheduled_arrival_time(
    rd_connection: &mut ConnectionManager,
    db_connection: &mut diesel::PgConnection,
    trip_id: &str,
    stop_sequence: u32,
) -> Result<i32, IngestorError> {
    let redis_key = RedisKey::StaticArrivalTime(trip_id, stop_sequence);

    // Key found in cache
    if let Ok(result) = rd_connection.get::<_, i32>(&redis_key).await {
        return Ok(result);
    }

    let time = stop_times::table
        .select(stop_times::arrival_time)
        .filter(stop_times::trip_id.eq(trip_id))
        .filter(stop_times::stop_sequence.eq(stop_sequence.cast_signed()))
        .first::<i32>(db_connection)?;

    // Cache the reponse
    let _ = rd_connection
        .set_ex::<_, _, ()>(&redis_key, time, 3600)
        .await;

    Ok(time)
}
