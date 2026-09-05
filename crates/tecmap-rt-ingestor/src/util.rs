use diesel::QueryDsl;
use redis::{AsyncCommands, aio::ConnectionManager};
use tecmap_db::schema::{routes, stop_times};

use crate::{enums::IngestorError, model::TripPointData};
use diesel::prelude::*;

pub async fn get_route_color_and_short_name(
    rd_connection: &mut ConnectionManager,
    db_connection: &mut diesel::PgConnection,
    route_id: &str,
) -> TripPointData {
    if let Ok(result) = rd_connection
        .hgetall::<_, TripPointData>(format!("static:route:{}", route_id))
        .await
    {
        return result;
    }

    match routes::table
        .select((routes::color, routes::short_name))
        .find(route_id)
        .get_result::<(Option<String>, String)>(db_connection)
    {
        Ok(data) => {
            let keys = TripPointData::new(data.1, data.0);

            let _ = rd_connection
                .hset_multiple::<String, _, _, String>(
                    format!("static:route:{}", route_id),
                    &keys.to_redis_pairs(),
                )
                .await;

            keys
        }
        // Fallback color
        Err(_) => TripPointData::default(),
    }
}

pub async fn get_scheduled_departure_time(
    rd_connection: &mut ConnectionManager,
    db_connection: &mut diesel::PgConnection,
    trip_id: &str,
    stop_sequence: u32,
) -> Result<i32, IngestorError> {
    let rediskey = format!("static:departure_time:{}:{}", trip_id, stop_sequence);

    // Key found in cache
    if let Ok(result) = rd_connection.get::<_, i32>(&rediskey).await {
        return Ok(result);
    }

    let time = stop_times::table
        .select(stop_times::departure_time)
        .filter(stop_times::trip_id.eq(trip_id))
        .filter(stop_times::stop_sequence.eq(stop_sequence as i32))
        .first::<i32>(db_connection)?;

    // Cache the reponse
    let _ = rd_connection
        .set_ex::<_, _, ()>(&rediskey, time, 3600)
        .await;

    Ok(time)
}

pub async fn get_scheduled_arrival_time(
    rd_connection: &mut ConnectionManager,
    db_connection: &mut diesel::PgConnection,
    trip_id: &str,
    stop_sequence: u32,
) -> Result<i32, IngestorError> {
    let rediskey = format!("static:arrival_time:{}:{}", trip_id, stop_sequence);

    // Key found in cache
    if let Ok(result) = rd_connection.get::<_, i32>(&rediskey).await {
        return Ok(result);
    }

    let time = stop_times::table
        .select(stop_times::arrival_time)
        .filter(stop_times::trip_id.eq(trip_id))
        .filter(stop_times::stop_sequence.eq(stop_sequence as i32))
        .first::<i32>(db_connection)?;

    // Cache the reponse
    let _ = rd_connection
        .set_ex::<_, _, ()>(&rediskey, time, 3600)
        .await;

    Ok(time)
}
