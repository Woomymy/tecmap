use diesel::{
    Insertable, Selectable,
    associations::Identifiable,
    deserialize::{Queryable, QueryableByName},
    pg::Pg,
};
use postgis_diesel::types::Point;
use serde::Serialize;

use crate::schema::stops;

#[derive(
    Debug, Clone, Insertable, Queryable, QueryableByName, Selectable, Serialize, Identifiable,
)]
#[diesel(
    table_name = stops,
    check_for_backend(Pg)
)]
pub struct Stop {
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

#[derive(Queryable, QueryableByName, Selectable, Serialize)]
#[diesel(
    table_name = stops,
    check_for_backend(Pg)
)]
pub struct StopSummary {
    pub id: String,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
}
