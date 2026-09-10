use std::fmt;

use redis::{ToRedisArgs, ToSingleRedisArg};

#[derive(thiserror::Error, Debug)]
pub enum IngestorError {
    #[error("Redis communication error: {0}")]
    RedisError(#[from] redis::RedisError),
    #[error("Database connection error: {0}")]
    DbError(#[from] diesel::result::Error),
}

#[derive(Debug, Clone)]
pub enum IngestorMessage {
    VehiclePositionsUpdated,
}

pub enum RedisKey<'a> {
    RtTopDelay,
    RtStopTimesUpdates(&'a str),
    RtTripUpdates(&'a str),
    RtTripVehicle(&'a str),
    RtVehicleTrip(&'a str),
    RtGeoIndex,
    RtGeoIndexExpire,
    StaticDepartureTime(&'a str, u32),
    StaticArrivalTime(&'a str, u32),
    StaticRoutePoint(&'a str),
}

impl<'a> fmt::Display for RedisKey<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            RedisKey::RtTopDelay => write!(f, "rt:top_delay"),
            RedisKey::RtStopTimesUpdates(trip_id) => write!(f, "rt:stop_times_updates:{}", trip_id),
            RedisKey::RtTripUpdates(trip_id) => write!(f, "rt:trip_updates:{}", trip_id),
            RedisKey::RtTripVehicle(trip_id) => write!(f, "rt:trip_vehicles:{}", trip_id),
            RedisKey::RtVehicleTrip(vehicle_id) => write!(f, "rt:vehicle:{}", vehicle_id),
            RedisKey::RtGeoIndex => write!(f, "rt:geo"),
            RedisKey::RtGeoIndexExpire => write!(f, "rt:geo:expire"),
            RedisKey::StaticDepartureTime(trip_id, stop_sequence) => {
                write!(f, "static:departure_time:{}:{}", trip_id, stop_sequence)
            }
            RedisKey::StaticArrivalTime(trip_id, stop_sequence) => {
                write!(f, "static:arrival_time:{}:{}", trip_id, stop_sequence)
            }
            RedisKey::StaticRoutePoint(route_id) => write!(f, "static:route:{}", route_id),
        }
    }
}

impl<'a> ToRedisArgs for RedisKey<'a> {
    fn write_redis_args<W>(&self, out: &mut W)
    where
        W: ?Sized + redis::RedisWrite,
    {
        out.write_arg(self.to_string().as_bytes());
    }
}
impl<'a> ToSingleRedisArg for RedisKey<'a> {}
