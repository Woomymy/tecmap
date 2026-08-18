use diesel::{
    Insertable, Selectable,
    associations::Identifiable,
    deserialize::{Queryable, QueryableByName},
    pg::Pg,
};
use postgis_diesel::types::{LineString, Point};

use crate::schema::shapes;
use crate::schema::shapes_lines;

#[derive(Insertable, Queryable, QueryableByName, Selectable, Identifiable)]
#[diesel(
    table_name = shapes,
    check_for_backend(Pg),
)]
pub struct Shape {
    pub id: String,
    pub pt_lat: f64,
    pub pt_lon: f64,
    pub pt_geom: Point,
    pub pt_sequence: i32,
}

#[derive(Queryable, QueryableByName, Selectable)]
#[diesel(
    table_name = shapes_lines,
    check_for_backend(Pg),
)]
pub struct ShapeLine {
    pub id: String,
    pub line_geom: LineString<Point>,
}
