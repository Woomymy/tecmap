// We don't want to rename the GTFS fields
#![allow(clippy::struct_field_names)]

use crate::utils::deserialize::{
    deserialize_bool_from_gtfs, deserialize_gtfs_time, deserialize_ymd,
};
use chrono::NaiveDate;
use serde::Deserialize;
use tecmap_db::enums::{
    DirectionType, DropOffType, ExceptionType, LocationType, PickUpType, RouteType,
    WheelchairBoarding,
};

#[derive(Debug, Deserialize)]
pub struct FeedInfoCsv {
    pub feed_start_date: String,
}

#[derive(Debug, Deserialize)]
pub struct StopCsv {
    pub stop_id: String,
    pub stop_code: Option<String>,
    pub stop_name: String,
    pub stop_desc: Option<String>,
    pub stop_lat: Option<f64>,
    pub stop_lon: Option<f64>,
    pub zone_id: String,
    pub location_type: Option<LocationType>,
    pub parent_station: Option<String>,
    pub platform_code: Option<String>,
    pub wheelchair_boarding: Option<WheelchairBoarding>,
}

#[derive(Debug, Deserialize)]
pub struct AgencyCsv {
    pub agency_id: String,
    pub agency_name: String,
    pub agency_url: String,
    pub agency_timezone: String,
    pub agency_lang: String,
    pub agency_phone: String,
}

#[derive(Debug, Deserialize)]
pub struct RouteCsv {
    pub route_id: String,
    pub agency_id: String,
    pub route_short_name: String,
    pub route_long_name: String,
    pub route_desc: Option<String>,
    pub route_type: RouteType,
    pub route_url: Option<String>,
    pub route_color: Option<String>,
    pub route_text_color: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ShapeCsv {
    pub shape_id: String,
    pub shape_pt_lat: f64,
    pub shape_pt_lon: f64,
    pub shape_pt_sequence: i32,
}

#[derive(Debug, Deserialize)]
pub struct CalendarExceptionCsv {
    pub service_id: String,
    #[serde(deserialize_with = "deserialize_ymd")]
    pub date: NaiveDate,
    pub exception_type: ExceptionType,
}

#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Deserialize)]
pub struct CalendarServiceCsv {
    pub service_id: String,
    #[serde(deserialize_with = "deserialize_bool_from_gtfs")]
    pub monday: bool,
    #[serde(deserialize_with = "deserialize_bool_from_gtfs")]
    pub tuesday: bool,
    #[serde(deserialize_with = "deserialize_bool_from_gtfs")]
    pub wednesday: bool,
    #[serde(deserialize_with = "deserialize_bool_from_gtfs")]
    pub thursday: bool,
    #[serde(deserialize_with = "deserialize_bool_from_gtfs")]
    pub friday: bool,
    #[serde(deserialize_with = "deserialize_bool_from_gtfs")]
    pub saturday: bool,
    #[serde(deserialize_with = "deserialize_bool_from_gtfs")]
    pub sunday: bool,
    #[serde(deserialize_with = "deserialize_ymd")]
    pub start_date: NaiveDate,
    #[serde(deserialize_with = "deserialize_ymd")]
    pub end_date: NaiveDate,
}

#[derive(Debug, Deserialize)]
pub struct TripCsv {
    pub route_id: String,
    pub service_id: String,
    pub trip_id: String,
    pub trip_short_name: Option<String>,
    pub direction_id: Option<DirectionType>,
    pub block_id: Option<String>,
    pub shape_id: Option<String>,
    pub trip_headsign: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct StopTimeCsv {
    pub trip_id: String,
    #[serde(deserialize_with = "deserialize_gtfs_time")]
    pub arrival_time: i32,
    #[serde(deserialize_with = "deserialize_gtfs_time")]
    pub departure_time: i32,
    pub stop_id: String,
    pub stop_sequence: i32,
    pub pickup_type: PickUpType,
    pub drop_off_type: DropOffType,
}
