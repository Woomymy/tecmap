use diesel::{
    Insertable, Selectable,
    associations::Identifiable,
    deserialize::{Queryable, QueryableByName},
    pg::Pg,
};
use postgis_diesel::types::Point;
use serde::Serialize;
use utoipa::ToSchema;

use crate::schema::stops;

/// Details of a stop
#[derive(
    Debug,
    Clone,
    Insertable,
    Queryable,
    QueryableByName,
    Selectable,
    Serialize,
    Identifiable,
    ToSchema,
)]
#[diesel(
    table_name = stops,
    check_for_backend(Pg)
)]
pub struct Stop {
    // The GTFS id of the stop
    #[schema(example = "H1ms290a")]
    pub id: String,
    /// The GTFS stop code
    pub code: Option<String>,
    /// The name of the stop
    #[schema(example = "MONS Lycée")]
    pub name: String,
    /// The description of the stop
    #[schema(example = "Boulevard Winston Churchill")]
    pub desc: Option<String>,
    /// Latitude of the stop
    #[schema(example = 50.460984)]
    pub lat: Option<f64>,
    /// Longitude of the stop
    #[schema(example = 3.955456)]
    pub lon: Option<f64>,
    #[schema(ignore)]
    #[serde(skip)]
    pub geom: Option<Point>,
    /// The stop zone id
    #[schema(example = "3101")]
    pub zone_id: String,
    /// The GTFS LocationType
    #[schema(example = 0)]
    pub location_type: Option<i16>,
    /// GTFS parent station id (if applicable)
    pub parent_station: Option<String>,
    /// GTFS platform code (if applicable)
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
