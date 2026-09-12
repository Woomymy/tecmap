use diesel::{
    Insertable, Selectable,
    associations::{Associations, Identifiable},
    deserialize::{Queryable, QueryableByName},
    pg::Pg,
};
use serde::Serialize;
use utoipa::ToSchema;

use crate::{enums::DropOffType, models::Trip};
use crate::{enums::PickUpType, schema::stop_times};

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
    ToSchema,
)]
#[diesel(
    table_name = stop_times,
    check_for_backend(Pg),
    belongs_to(Trip),
    primary_key(trip_id, stop_sequence)
)]
pub struct StopTime {
    #[serde(skip)]
    #[schema(ignore)]
    pub trip_id: String,
    /// Arrival time in seconds after midnight
    #[schema(example = 3600)]
    pub arrival_time: i32,
    /// Departure time in seconds after midnight
    #[schema(example = 3600)]
    pub departure_time: i32,
    /// The GTFS stop id
    #[schema(example = "H1ms290a")]
    pub stop_id: String,
    /// The `stop_sequence` of the stop in the trip
    #[schema(example = 2)]
    pub stop_sequence: i32,
    /// The GTFS `PickUpType` for the stop
    #[schema(example = 0)]
    pub pickup_type: PickUpType,
    /// The GTFS `DropOffType` for the stop
    #[schema(example = 0)]
    pub drop_off_type: DropOffType,
}
