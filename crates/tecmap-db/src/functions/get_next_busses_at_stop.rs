use chrono::NaiveDateTime;
use diesel::{
    PgConnection, RunQueryDsl,
    deserialize::QueryableByName,
    pg::Pg,
    sql_types::{Integer, Text, Timestamp},
};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(QueryableByName, Serialize, Clone, Debug, ToSchema)]
#[diesel(check_for_backend(Pg))]
pub struct NextBussesAtStopResponse {
    /// The GTFS trip id
    #[schema(example = "56028209-C2026-choi-Sem-N-3-12")]
    #[diesel(sql_type = Text)]
    pub trip_id: String,
    /// Trip headsign (usually direction)
    #[schema(example = "Charleroi")]
    #[diesel(sql_type = Text)]
    pub trip_headsign: String,
    /// The name of the last stop of the trip
    #[schema(example = "CHARLEROI Parc (M)")]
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
    /// The arrival delay (if any)
    #[schema(example = 360)]
    #[diesel(sql_type = Integer)]
    pub arrival_delay: i32,
    /// The departure delay (if any)
    #[schema(example = 0)]
    #[diesel(sql_type = Integer)]
    pub departure_delay: i32,
    /// The GTFS schedule relationship
    #[diesel(sql_type = Text)]
    pub schedule_relation: String,
}

/// Informations about the next busses passing at a stop
#[derive(Serialize, Clone, Debug, ToSchema)]
pub struct NextBussesAtStopData {
    /// True if the response data is from real time sources
    pub real_time: bool,
    /// List of all stops of the trip
    pub data: NextBussesAtStopResponse,
}

pub fn get_next_busses_at_stop(
    connection: &mut PgConnection,
    target_stop_id: &str,
    target_ts: NaiveDateTime,
    response_limit: i32,
) -> Result<Vec<NextBussesAtStopData>, diesel::result::Error> {
    match diesel::sql_query("SELECT *, 0 as arrival_delay, 0 as departure_delay, 'SCHEDULED' as schedule_relation FROM get_next_busses_at($1, $2) LIMIT $3;")
        .bind::<Text, _>(target_stop_id)
        .bind::<Timestamp, _>(target_ts)
        .bind::<Integer, _>(response_limit)
        .load::<NextBussesAtStopResponse>(connection)
    {
        Ok(r) => Ok(r.iter().map(|d| NextBussesAtStopData {
            real_time: false,
            data: d.clone()
        }).collect()),
        Err(e) => Err(e)
    }
}

pub fn get_busses_at_between(
    connection: &mut PgConnection,
    target_stop_id: &str,
    target_ts: NaiveDateTime,
    start_ts: i32,
    end_ts: i32,
) -> Result<Vec<NextBussesAtStopData>, diesel::result::Error> {
    match diesel::sql_query(
        "
        SELECT *, 0 as arrival_delay, 0 as departure_delay, 'SCHEDULED' as schedule_relation
        FROM get_busses_at_between($1, $2, $3, $4);",
    )
    .bind::<Text, _>(target_stop_id)
    .bind::<Timestamp, _>(target_ts)
    .bind::<Integer, _>(start_ts)
    .bind::<Integer, _>(end_ts)
    .load::<NextBussesAtStopResponse>(connection)
    {
        Ok(r) => Ok(r
            .iter()
            .map(|d| NextBussesAtStopData {
                real_time: false,
                data: d.clone(),
            })
            .collect()),
        Err(e) => Err(e),
    }
}
