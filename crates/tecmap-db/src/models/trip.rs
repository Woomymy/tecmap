use diesel::{
    Insertable, Selectable,
    associations::{Associations, Identifiable},
    deserialize::{Queryable, QueryableByName},
    pg::Pg,
};

use crate::models::Route;
use crate::models::ShapeLine;
use crate::schema::trips;
use crate::{enums::DirectionType, models::CalendarService};

#[derive(Insertable, Queryable, QueryableByName, Selectable, Identifiable, Associations)]
#[diesel(
    table_name = trips,
    check_for_backend(Pg),
    belongs_to(CalendarService, foreign_key = service_id),
    belongs_to(Route),
    belongs_to(ShapeLine, foreign_key = shape_id)
)]
pub struct Trip {
    pub id: String,
    pub short_name: Option<String>,
    pub direction_id: Option<DirectionType>,
    pub block_id: Option<String>,
    pub headsign: Option<String>,
    pub service_id: String,
    pub route_id: String,
    pub shape_id: Option<String>,
}
