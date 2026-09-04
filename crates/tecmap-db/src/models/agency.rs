use diesel::{
    Insertable, Selectable,
    associations::Identifiable,
    deserialize::{Queryable, QueryableByName},
    pg::Pg,
};

use crate::schema::agencies;

#[derive(Insertable, Identifiable, Queryable, QueryableByName, Selectable)]
#[diesel(
    table_name = agencies,
    check_for_backend(Pg)
)]
pub struct Agency {
    pub id: String,
    pub name: String,
    pub url: String,
    pub timezone: String,
    pub lang: String,
    pub phone: String,
}
