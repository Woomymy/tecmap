use diesel::sql_types::{Double, Integer, Nullable};
use postgis_diesel::sql_types::Geometry;

diesel::define_sql_function! {
    fn st_makeenvelope(
        min_lon: Double,
        min_lat: Double,
        max_lon: Double,
        max_lat: Double,
        srid: Integer
    ) -> Geometry;
}

diesel::define_sql_function! {
    fn st_x(geom: Nullable<Geometry>) -> Nullable<Double>;
}

diesel::define_sql_function! {
    fn st_y(geom: Nullable<Geometry>) -> Nullable<Double>;
}

diesel::define_sql_function! {
    fn st_intersects(geom_a: Geometry, geom_b: Geometry) -> Bool;
}
