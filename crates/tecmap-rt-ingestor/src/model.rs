use std::collections::HashMap;

use redis::FromRedisValue;
use serde::{Deserialize, Serialize};
use tecmap_common::EnumAsStr;
use tecmap_db::enums::{RouteType, StopScheduleRelationship, TripScheduleRelationship};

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
    pub route_text_color: String,
    pub route_short_name: String,
    pub trip_id: String,
    pub route_type: RouteType,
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
    pub text_color: String,
    pub short_name: String,
    pub r#type: RouteType,
}

impl TripPointData {
    #[must_use]
    pub fn new(
        short_name: String,
        color: Option<String>,
        text_color: Option<String>,
        r#type: RouteType,
    ) -> Self {
        Self {
            color: color.unwrap_or_else(|| String::from("FFFFFF")),
            text_color: text_color.unwrap_or_else(|| String::from("000000")),
            short_name,
            r#type,
        }
    }

    #[must_use]
    pub fn to_redis_pairs(&self) -> [(&'static str, String); 4] {
        [
            ("color", self.color.clone()),
            ("text_color", self.text_color.clone()),
            ("short_name", self.short_name.clone()),
            ("type", (self.r#type as i64).to_string()),
        ]
    }
}

impl Default for TripPointData {
    fn default() -> Self {
        Self {
            color: String::from("FFFFFF"),
            text_color: String::from("000000"),
            short_name: String::from("No"),
            r#type: RouteType::Bus,
        }
    }
}

impl FromRedisValue for TripPointData {
    fn from_redis_value(v: redis::Value) -> Result<Self, redis::ParsingError> {
        let mut pairs: HashMap<String, String> = FromRedisValue::from_redis_value(v)?;

        if let (Some(color), Some(text_color), Some(short_name), Some(r#type)) = (
            pairs.remove("color"),
            pairs.remove("text_color"),
            pairs.remove("short_name"),
            pairs.remove("type"),
        ) {
            let parsed_type = r#type
                .parse::<i16>()
                .map_err(|e| redis::ParsingError::from(e.to_string()))?;
            Ok(Self {
                color,
                text_color,
                short_name,
                r#type: RouteType::try_from(parsed_type)?,
            })
        } else {
            Err(redis::ParsingError::from(
                "Fields `color`, `text_color`, `short_name` or `type` missing",
            ))
        }
    }
}
