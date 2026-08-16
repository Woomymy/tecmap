use diesel::{deserialize::QueryableByName, pg::Pg};
use serde::Serialize;
use diesel::sql_types::*;

#[derive(QueryableByName, Serialize)]
#[diesel(check_for_backend(Pg))]
pub struct StopSummaryDto {
    #[diesel(sql_type = Text)]
    pub id: String,
    #[diesel(sql_type = Nullable<Text>)]
    pub name: Option<String>,
    #[diesel(sql_type = Double)]
    pub lat: f64,
    #[diesel(sql_type = Double)]
    pub lon: f64,
}
