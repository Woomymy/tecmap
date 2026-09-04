use chrono::NaiveDateTime;
use diesel::{
    PgConnection, RunQueryDsl,
    deserialize::QueryableByName,
    pg::Pg,
    sql_types::{Integer, Text, Timestamp},
};
use serde::Serialize;

#[derive(QueryableByName, Serialize, Clone, Debug)]
#[diesel(check_for_backend(Pg))]
pub struct NextBussesAtStopResponse {
    #[diesel(sql_type = Text)]
    pub trip_id: String,
    #[diesel(sql_type = Text)]
    pub trip_headsign: String,
    #[diesel(sql_type = Text)]
    pub trip_last_stop_name: String,
    #[diesel(sql_type = Integer)]
    pub arrival_time: i32,
    #[diesel(sql_type = Integer)]
    pub departure_time: i32,
    #[diesel(sql_type = Integer)]
    pub stop_sequence: i32,
    #[diesel(sql_type = Text)]
    pub route_id: String,
    #[diesel(sql_type = Text)]
    pub route_short_name: String,
    #[diesel(sql_type = Text)]
    pub route_color: String,
    #[diesel(sql_type = Integer)]
    pub arrival_delay: i32,
    #[diesel(sql_type = Integer)]
    pub departure_delay: i32,
    #[diesel(sql_type = Text)]
    pub schedule_relation: String,
}

#[derive(Serialize, Clone, Debug)]
pub struct NextBussesAtStopData {
    pub real_time: bool,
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
