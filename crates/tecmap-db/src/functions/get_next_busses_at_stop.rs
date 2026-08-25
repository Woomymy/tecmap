use chrono::{NaiveDateTime};
use diesel::{PgConnection, RunQueryDsl, deserialize::QueryableByName, pg::Pg, sql_types::{Integer, Text, Timestamp}};
use serde::Serialize;

#[derive(QueryableByName, Serialize)]
#[diesel(check_for_backend(Pg))]
pub struct NextBussesAtStopResponse {
    #[diesel(sql_type = Text)]
    trip_id: String,
    #[diesel(sql_type = Text)]
    trip_headsign: String,
    #[diesel(sql_type = Text)]
    trip_last_stop_name: String,
    #[diesel(sql_type = Integer)]
    arrival_time: i32,
    #[diesel(sql_type = Integer)]
    departure_time: i32,
    #[diesel(sql_type = Integer)]
    stop_sequence: i32,
    #[diesel(sql_type = Text)]
    route_id: String,
    #[diesel(sql_type = Text)]
    route_short_name: String,
    #[diesel(sql_type = Text)]
    route_color: String,
}

pub fn get_next_busses_at_stop(
    connection: &mut PgConnection,
    target_stop_id: String,
    target_ts: NaiveDateTime,
    response_limit: i32
) -> Result<Vec<NextBussesAtStopResponse>, diesel::result::Error> {
    diesel::sql_query("SELECT * FROM get_next_busses_at($1, $2) LIMIT $3;")
        .bind::<Text, _>(target_stop_id)
        .bind::<Timestamp, _>(target_ts)
        .bind::<Integer, _>(response_limit)
        .load::<NextBussesAtStopResponse>(connection)
}
