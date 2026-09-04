use diesel::{
    Insertable, Selectable,
    associations::{Associations, Identifiable},
    deserialize::{Queryable, QueryableByName},
    pg::Pg,
};
use serde::Serialize;

use crate::models::Trip;
use crate::schema::stop_times;

#[derive(
    Debug,
    Serialize,
    Clone,
    Insertable,
    Queryable,
    QueryableByName,
    Identifiable,
    Associations,
    Selectable,
)]
#[diesel(
    table_name = stop_times,
    check_for_backend(Pg),
    belongs_to(Trip),
    primary_key(trip_id, stop_sequence)
)]
pub struct StopTime {
    pub trip_id: String,
    pub arrival_time: i32,
    pub departure_time: i32,
    pub stop_id: String,
    pub stop_sequence: i32,
    pub pickup_type: i16,
    pub drop_off_type: i16,
}
