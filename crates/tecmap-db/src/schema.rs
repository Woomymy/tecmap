// @generated automatically by Diesel CLI.

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::*;

    agencies (id) {
        id -> Varchar,
        name -> Varchar,
        url -> Varchar,
        timezone -> Varchar,
        lang -> Varchar,
        phone -> Varchar,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::*;

    calendar_exceptions (service_id, exception_date) {
        service_id -> Varchar,
        exception_date -> Date,
        exception_type -> Int2,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::*;

    calendar_services (service_id) {
        service_id -> Varchar,
        monday -> Bool,
        tuesday -> Bool,
        wednesday -> Bool,
        thursday -> Bool,
        friday -> Bool,
        saturday -> Bool,
        sunday -> Bool,
        start_date -> Date,
        end_date -> Date,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::*;

    feed_info (feed_start_date) {
        feed_start_date -> Varchar,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::*;

    routes (id) {
        id -> Varchar,
        agency_id -> Varchar,
        short_name -> Varchar,
        long_name -> Varchar,
        desc -> Nullable<Varchar>,
        #[sql_name = "type"]
        type_ -> Int2,
        url -> Nullable<Varchar>,
        #[max_length = 6]
        color -> Nullable<Varchar>,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::*;

    shapes (id, pt_sequence) {
        id -> Varchar,
        pt_lat -> Float8,
        pt_lon -> Float8,
        pt_geom -> Geometry,
        pt_sequence -> Int4,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::*;

    shapes_lines (id) {
        id -> Varchar,
        line_geom -> Geometry,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::*;

    spatial_ref_sys (srid) {
        srid -> Int4,
        #[max_length = 256]
        auth_name -> Nullable<Varchar>,
        auth_srid -> Nullable<Int4>,
        #[max_length = 2048]
        srtext -> Nullable<Varchar>,
        #[max_length = 2048]
        proj4text -> Nullable<Varchar>,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::*;

    stop_times (trip_id, stop_sequence) {
        trip_id -> Varchar,
        arrival_time -> Int4,
        departure_time -> Int4,
        stop_id -> Varchar,
        stop_sequence -> Int4,
        pickup_type -> Int2,
        drop_off_type -> Int2,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::*;

    stops (id) {
        id -> Text,
        code -> Nullable<Text>,
        name -> Text,
        desc -> Nullable<Text>,
        lat -> Nullable<Float8>,
        lon -> Nullable<Float8>,
        geom -> Nullable<Geometry>,
        zone_id -> Text,
        location_type -> Nullable<Int2>,
        parent_station -> Nullable<Text>,
        platform_code -> Nullable<Text>,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::*;

    trips (id) {
        id -> Varchar,
        short_name -> Nullable<Varchar>,
        direction_id -> Nullable<Int2>,
        block_id -> Nullable<Varchar>,
        headsign -> Nullable<Varchar>,
        service_id -> Varchar,
        route_id -> Varchar,
        shape_id -> Nullable<Varchar>,
    }
}

diesel::joinable!(calendar_exceptions -> calendar_services (service_id));
diesel::joinable!(routes -> agencies (agency_id));
diesel::joinable!(stop_times -> stops (stop_id));
diesel::joinable!(stop_times -> trips (trip_id));
diesel::joinable!(trips -> calendar_services (service_id));
diesel::joinable!(trips -> routes (route_id));
diesel::joinable!(trips -> shapes_lines (shape_id));

diesel::allow_tables_to_appear_in_same_query!(
    agencies,
    calendar_exceptions,
    calendar_services,
    feed_info,
    routes,
    shapes,
    shapes_lines,
    spatial_ref_sys,
    stop_times,
    stops,
    trips,
);
