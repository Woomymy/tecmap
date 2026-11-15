diesel::table! {
    #[allow(clippy::wildcard_imports)]
    use diesel::sql_types::*;

    stop_lines (stop_id, route_short_name) {
        stop_id -> Varchar,
        route_short_name -> Varchar,
        route_color -> VarChar,
        route_text_color -> VarChar,
        heading -> Nullable<Varchar>,
    }
}
