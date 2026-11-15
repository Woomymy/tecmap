use std::ops;

use chrono::NaiveDateTime;
use diesel::{
    PgConnection, RunQueryDsl,
    deserialize::{Queryable, QueryableByName},
    pg::Pg,
    sql_types::{Integer, Text, Timestamp},
};
use serde::Serialize;
use utoipa::ToSchema;

use crate::enums::StopScheduleRelationship;

#[derive(Queryable, QueryableByName, Serialize, Clone, Debug, ToSchema)]
#[diesel(check_for_backend(Pg))]
pub struct StaticVehicleVisit {
    /// The GTFS trip id
    #[schema(example = "56028209-C2026-choi-Sem-N-3-12")]
    #[diesel(sql_type = Text)]
    pub trip_id: String,
    /// Trip headsign (usually direction)
    #[schema(example = "Charleroi")]
    #[diesel(sql_type = Text)]
    pub trip_headsign: String,
    /// The name of the last stop of the trip
    /// Deprecated in favor of `trip_headsign`
    #[schema(example = "CHARLEROI Parc (M)", deprecated)]
    #[diesel(sql_type = Text)]
    pub trip_last_stop_name: String,
    /// Arrival time in seconds after midnight
    #[schema(example = 3600)]
    #[diesel(sql_type = Integer)]
    pub arrival_time: i32,
    /// Departure time in seconds after midnight
    #[schema(example = 3600)]
    #[diesel(sql_type = Integer)]
    pub departure_time: i32,
    /// The GTFS stop sequence
    #[schema(example = 2)]
    #[diesel(sql_type = Integer)]
    pub stop_sequence: i32,
    /// The GTFS route id
    #[schema(example = "0086-21633")]
    #[diesel(sql_type = Text)]
    pub route_id: String,
    /// The route short name
    #[schema(example = "365a")]
    #[diesel(sql_type = Text)]
    pub route_short_name: String,
    /// The route color
    #[schema(example = "ff00ff")]
    #[diesel(sql_type = Text)]
    pub route_color: String,
    /// The route text color
    #[schema(example = "000000")]
    #[diesel(sql_type = Text)]
    pub route_text_color: String,
}

/// A stop visit by a vehicle
#[derive(Debug, Serialize, ToSchema, Clone)]
pub struct RealTimeVehicleVisit {
    #[serde(flatten)]
    theorical: StaticVehicleVisit,
    /// The arrival delay (if any)
    pub arrival_delay: i32,
    /// The departure delay (if any)
    pub departure_delay: i32,
    /// GTFS `ScheduleRelationship`
    pub schedule_relationship: StopScheduleRelationship,
    /// True if the response data is from real time sources
    pub real_time: bool,
}

impl ops::Deref for RealTimeVehicleVisit {
    type Target = StaticVehicleVisit;

    fn deref(&self) -> &Self::Target {
        &self.theorical
    }
}

impl ops::DerefMut for RealTimeVehicleVisit {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.theorical
    }
}

impl From<StaticVehicleVisit> for RealTimeVehicleVisit {
    fn from(value: StaticVehicleVisit) -> Self {
        Self {
            theorical: value,
            arrival_delay: 0,
            departure_delay: 0,
            schedule_relationship: StopScheduleRelationship::Scheduled,
            real_time: false,
        }
    }
}

/// Get the next visits of a stop in database
///
/// # Errors
///
/// - Diesel Errors
pub fn get_next_stop_visits_from_db(
    connection: &mut PgConnection,
    target_stop_id: &str,
    target_ts: NaiveDateTime,
    start_ts: i32,
    end_ts: i32,
) -> Result<Vec<RealTimeVehicleVisit>, diesel::result::Error> {
    diesel::sql_query("SELECT (get_busses_at_between($1, $2, $3, $4)).*")
        .bind::<Text, _>(target_stop_id)
        .bind::<Timestamp, _>(target_ts)
        .bind::<Integer, _>(start_ts)
        .bind::<Integer, _>(end_ts)
        .load::<StaticVehicleVisit>(connection)
        .map(|v| v.into_iter().map(RealTimeVehicleVisit::from).collect())
}
