use diesel::{
    Insertable, Selectable,
    associations::{Associations, Identifiable},
    deserialize::{Queryable, QueryableByName},
    pg::Pg,
};

use crate::schema::routes;
use crate::{enums::RouteType, models::Agency};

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
    pub route_type: RouteType,
    pub url: Option<String>,
    pub color: Option<String>,
    pub text_color: Option<String>,
}
