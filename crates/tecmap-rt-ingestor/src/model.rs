use std::collections::HashMap;

use redis::FromRedisValue;
use serde::{Deserialize, Serialize};
use tecmap_common::EnumAsStr;
use tecmap_db::enums::{StopScheduleRelationship, TripScheduleRelationship};

#[derive(Serialize, Deserialize)]
pub struct VehicleDto {
    pub vehicle_id: String,
    pub pos_lat: f64,
    pub pos_lon: f64,
    pub speed: f32,
    pub bearing: f32,
    pub next_stop_id: Option<String>,
    pub next_stop_sequence: Option<u32>,
    pub is_stopped: bool,
    pub route_color: String,
    pub route_short_name: String,
    pub trip_id: String,
}

#[derive(Serialize, Deserialize)]
pub struct StopTimeUpdateDto {
    pub stop_id: String,
    pub stop_sequence: i32,
    pub arrival_delay: i32,
    pub departure_delay: i32,
    pub schedule_relationship: StopScheduleRelationship,
}

#[derive(Serialize, Deserialize)]
pub struct TripUpdateData<'a> {
    pub start_time: &'a str,
    pub start_date: &'a str,
    pub schedule_relationship: TripScheduleRelationship,
}

impl<'a> TripUpdateData<'a> {
    #[must_use]
    pub fn to_redis_pairs(&self) -> [(&'static str, &'a str); 3] {
        [
            ("start_time", self.start_time),
            ("start_date", self.start_date),
            ("schedule_relationship", self.schedule_relationship.to_str()),
        ]
    }
}

#[derive(Serialize, Deserialize)]
pub struct TripPointData {
    pub color: String,
    pub short_name: String,
}

impl TripPointData {
    #[must_use]
    pub fn new(short_name: String, color: Option<String>) -> Self {
        Self {
            color: color.unwrap_or_else(|| String::from("FFFFFF")),
            short_name,
        }
    }

    #[must_use]
    pub fn to_redis_pairs(&self) -> [(&'static str, String); 2] {
        [
            ("color", self.color.clone()),
            ("short_name", self.short_name.clone()),
        ]
    }
}

impl Default for TripPointData {
    fn default() -> Self {
        Self {
            color: String::from("FFFFFF"),
            short_name: String::from("No"),
        }
    }
}

impl FromRedisValue for TripPointData {
    fn from_redis_value(v: redis::Value) -> Result<Self, redis::ParsingError> {
        let mut pairs: HashMap<String, String> = FromRedisValue::from_redis_value(v)?;

        if let (Some(color), Some(short_name)) = (pairs.remove("color"), pairs.remove("short_name"))
        {
            Ok(Self { color, short_name })
        } else {
            Err(redis::ParsingError::from(
                "Fields `color` and `short_name` missing",
            ))
        }
    }
}
