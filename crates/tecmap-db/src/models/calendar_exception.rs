use chrono::NaiveDate;
use diesel::{
    Insertable, Selectable,
    associations::{Associations, Identifiable},
    deserialize::{Queryable, QueryableByName},
    pg::Pg,
};

use crate::{enums::ExceptionType, models::CalendarService, schema::calendar_exceptions};

#[derive(Insertable, Identifiable, Selectable, Queryable, QueryableByName, Associations)]
#[diesel(
    table_name = calendar_exceptions,
    check_for_backend(Pg),
    belongs_to(CalendarService, foreign_key = service_id),
    primary_key(service_id, exception_date)
)]
pub struct CalendarException {
    pub service_id: String,
    pub exception_date: NaiveDate,
    pub exception_type: ExceptionType,
}
