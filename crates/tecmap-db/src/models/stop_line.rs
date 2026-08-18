use diesel::{
    Selectable,
    deserialize::{Queryable, QueryableByName},
    pg::Pg,
};
use serde::Serialize;

use crate::view_schema::stop_lines;

#[derive(Queryable, QueryableByName, Selectable, Serialize)]
#[diesel(
    table_name = stop_lines,
    check_for_backend(Pg),
)]
pub struct StopLine {
    pub stop_id: String,
    pub route_short_name: String,
    pub route_color: String,
    pub heading: Option<String>,
}
