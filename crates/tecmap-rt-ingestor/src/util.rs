use std::collections::HashMap;

use diesel::QueryDsl;
use redis::{AsyncCommands, aio::ConnectionManager};
use tecmap_db::schema::{routes, stop_times};

use crate::enums::IngestorError;
use diesel::prelude::*;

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
