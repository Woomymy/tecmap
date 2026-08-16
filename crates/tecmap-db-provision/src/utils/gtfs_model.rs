use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct StopCsv {
    pub stop_id: String,
    pub stop_code: Option<String>,
    pub stop_name: String,
    pub stop_desc: Option<String>,
    pub stop_lat: Option<f64>,
    pub stop_lon: Option<f64>,
    pub zone_id: String,
    pub location_type: Option<i16>,
    pub parent_station: Option<String>,
    pub platform_code: Option<String>,
}
