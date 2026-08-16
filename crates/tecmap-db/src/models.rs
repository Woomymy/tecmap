use diesel::Insertable;
use postgis_diesel::types::Point;
use super::schema::*;

#[derive(Insertable)]
#[diesel(table_name = stops)]
pub struct NewStop {
    pub id: String,
    pub code: Option<String>,
    pub name: String,
    pub desc: Option<String>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub geom: Option<Point>,
    pub zone_id: String,
    pub location_type: Option<i16>,
    pub parent_station: Option<String>,
    pub platform_code: Option<String>,
}
