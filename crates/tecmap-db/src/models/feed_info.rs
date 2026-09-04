use diesel::{
    Insertable, Selectable,
    deserialize::{Queryable, QueryableByName},
    pg::Pg,
};

use crate::schema::feed_info;

#[derive(Insertable, Queryable, QueryableByName, Selectable)]
#[diesel(
    table_name = feed_info,
    check_for_backend(Pg),
)]
pub struct FeedInfo {
    pub feed_start_date: String,
}
