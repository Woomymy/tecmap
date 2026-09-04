use diesel::{
    Insertable, Selectable,
    associations::{Associations, Identifiable},
    deserialize::{Queryable, QueryableByName},
    pg::Pg,
};

use crate::models::Agency;
use crate::schema::routes;

#[derive(Insertable, Identifiable, Queryable, QueryableByName, Selectable, Associations)]
#[diesel(
    table_name = routes,
    check_for_backend(Pg),
    belongs_to(Agency)
)]
pub struct Route {
    pub id: String,
    pub agency_id: String,
    pub short_name: String,
    pub long_name: String,
    pub desc: Option<String>,
    #[diesel(column_name = "type_")]
    pub route_type: i16,
    pub url: Option<String>,
    pub color: Option<String>,
}
