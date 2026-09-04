use serde::{Deserialize, Serialize};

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
    pub trip_id: String,
}

#[derive(Serialize, Deserialize)]
pub struct StopTimeUpdateDto {
    pub stop_id: String,
    pub stop_sequence: i32,
    pub arrival_delay: i32,
    pub departure_delay: i32,
    pub schedule_relationship: String,
}

#[derive(Serialize, Deserialize)]
pub struct TripUpdateDto {
    pub trip_id: String,
    pub route_id: String,
    pub stop_times_updates: Vec<StopTimeUpdateDto>,
}
