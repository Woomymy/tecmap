// @generated automatically by Diesel CLI.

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

diesel::allow_tables_to_appear_in_same_query!(spatial_ref_sys, stops,);
