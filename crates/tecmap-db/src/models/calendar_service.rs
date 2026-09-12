use chrono::NaiveDate;
use diesel::{
    Insertable, Selectable,
    associations::Identifiable,
    deserialize::{Queryable, QueryableByName},
    pg::Pg,
};

use crate::schema::calendar_services;

#[allow(clippy::struct_excessive_bools)]
#[derive(Insertable, Identifiable, Queryable, QueryableByName, Selectable)]
#[diesel(
    table_name = calendar_services,
    check_for_backend(Pg),
    primary_key(service_id)
)]
pub struct CalendarService {
    pub service_id: String,
    pub monday: bool,
    pub tuesday: bool,
    pub wednesday: bool,
    pub thursday: bool,
    pub friday: bool,
    pub saturday: bool,
    pub sunday: bool,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
}
