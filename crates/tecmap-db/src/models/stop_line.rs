use diesel::{
    Selectable,
    deserialize::{Queryable, QueryableByName},
    pg::Pg,
};
use serde::Serialize;
use utoipa::ToSchema;

use crate::view_schema::stop_lines;

#[derive(Queryable, QueryableByName, Selectable, Serialize, ToSchema)]
#[diesel(
    table_name = stop_lines,
    check_for_backend(Pg),
)]
pub struct StopLine {
    /// The GTFS stop id
    pub stop_id: String,
    /// The short name of the route
    pub route_short_name: String,
    /// The color of the route
    pub route_color: String,
    /// Text color used to write on the route color
    pub route_text_color: String,
    /// Headsign of the trip passing at the stop
    pub heading: Option<String>,
}
