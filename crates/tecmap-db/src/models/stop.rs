use diesel::{
    Insertable, Selectable,
    associations::Identifiable,
    deserialize::{Queryable, QueryableByName},
    pg::Pg,
};
use postgis_diesel::types::Point;
use serde::Serialize;
use utoipa::ToSchema;

use crate::{
    enums::{LocationType, WheelchairBoarding},
    schema::stops,
};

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
    #[schema(example = 50.460_984)]
    pub lat: Option<f64>,
    /// Longitude of the stop
    #[schema(example = 3.955_456)]
    pub lon: Option<f64>,
    #[schema(ignore)]
    #[serde(skip)]
    pub geom: Option<Point>,
    /// The stop zone id
    #[schema(example = "3101")]
    pub zone_id: String,
    /// The GTFS `LocationType`
    #[schema(example = LocationType::StopOrPlatform)]
    pub location_type: Option<LocationType>,
    /// GTFS parent station id (if applicable)
    pub parent_station: Option<String>,
    /// GTFS platform code (if applicable)
    pub platform_code: Option<String>,
    /// Wheelchair boarding at the stop
    #[schema(example = WheelchairBoarding::NoData)]
    pub wheelchair_boarding: WheelchairBoarding,
}

#[derive(Queryable, QueryableByName, Selectable, Serialize)]
#[diesel(
    table_name = stops,
    check_for_backend(Pg)
)]
pub struct StopSummary {
    pub id: String,
    pub lon: Option<f64>,
    pub lat: Option<f64>,
}
