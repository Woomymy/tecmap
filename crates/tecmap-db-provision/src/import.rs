use std::fs::File;

use csv::Reader;
use diesel::{PgConnection, RunQueryDsl, insert_into, sql_query};
use postgis_diesel::types::Point;
use sloggrs::info;
use tecmap_db::{
    enums::WheelchairBoarding,
    models,
    schema::{
        agencies::dsl::*, calendar_exceptions::dsl::*, calendar_services::dsl::*, routes::dsl::*,
        shapes::dsl::*, stop_times::dsl::*, stops::dsl::*, trips::dsl::*,
    },
};

use crate::utils::{error::ProvisionError, gtfs_model as gtfs};

// Estimated size of a chunk (insertion limit), 65535 values divided by 11 columns
const STOPS_CHUNK: usize = 65535 / 11;
const AGENCY_CHUNK: usize = 65535 / 5;
const ROUTES_CHUNK: usize = 65535 / 10;
const SHAPES_CHUNK: usize = 65535 / 5;
const CALENDAR_CHUNK: usize = 65535 / 11;
const CALENDAR_DATES_CHUNK: usize = 65535 / 5;
const TRIPS_CHUNK: usize = 65535 / 9;
const STOP_TIMES_CHUNK: usize = 65535 / 8;

pub fn import_stops(
    reader: &mut Reader<File>,
    connection: &mut PgConnection,
) -> Result<(), ProvisionError> {
    info!("Importing stops");

    let mut new_stops: Vec<models::Stop> = Vec::with_capacity(STOPS_CHUNK);
    // Wait for the full transaction to finish before checking foreign keys (for parent stations)
    sql_query("SET CONSTRAINTS stops_parent_station_fkey DEFERRED").execute(connection)?;

    for record in reader.deserialize::<gtfs::StopCsv>() {
        let stop = record?;

        let point: Option<Point> = if let Some(latitude) = stop.stop_lat
            && let Some(longitude) = stop.stop_lon
        {
            Some(Point {
                x: longitude,
                y: latitude,
                srid: Some(4326),
            })
        } else {
            None
        };

        new_stops.push(models::Stop {
            id: stop.stop_id,
            code: stop.stop_code,
            name: stop.stop_name,
            desc: stop.stop_desc,
            lat: stop.stop_lat,
            lon: stop.stop_lon,
            geom: point,
            zone_id: stop.zone_id,
            location_type: stop.location_type,
            parent_station: stop.parent_station,
            platform_code: stop.platform_code,
            wheelchair_boarding: stop
                .wheelchair_boarding
                .unwrap_or(WheelchairBoarding::NoData),
        });

        if new_stops.len() >= new_stops.capacity() {
            insert_into(stops).values(&new_stops).execute(connection)?;
            new_stops.clear();
        }
    }

    println!("Importing {} stops", new_stops.len());

    insert_into(stops).values(new_stops).execute(connection)?;

    Ok(())
}

pub fn import_agencies(
    reader: &mut Reader<File>,
    connection: &mut PgConnection,
) -> Result<(), ProvisionError> {
    info!("Importing agencies");
    let mut collected: Vec<models::Agency> = Vec::with_capacity(AGENCY_CHUNK);

    for record in reader.deserialize::<gtfs::AgencyCsv>() {
        let agency = record?;

        collected.push(models::Agency {
            id: agency.agency_id,
            name: agency.agency_name,
            url: agency.agency_url,
            timezone: agency.agency_timezone,
            lang: agency.agency_lang,
            phone: agency.agency_phone,
        });

        if collected.len() >= collected.capacity() {
            insert_into(agencies)
                .values(&collected)
                .execute(connection)?;
            collected.clear();
        }
    }

    insert_into(agencies)
        .values(collected)
        .execute(connection)?;

    Ok(())
}

pub fn import_routes(
    reader: &mut Reader<File>,
    connection: &mut PgConnection,
) -> Result<(), ProvisionError> {
    info!("Importing routes");
    let mut collected: Vec<models::Route> = Vec::with_capacity(ROUTES_CHUNK);

    for record in reader.deserialize::<gtfs::RouteCsv>() {
        let route = record?;

        collected.push(models::Route {
            id: route.route_id,
            agency_id: route.agency_id,
            short_name: route.route_short_name,
            long_name: route.route_long_name,
            desc: route.route_desc,
            route_type: route.route_type,
            url: route.route_url,
            color: route.route_color,
            text_color: route.route_text_color,
        });

        if collected.len() >= collected.capacity() {
            insert_into(routes).values(&collected).execute(connection)?;
            collected.clear();
        }
    }

    insert_into(routes).values(collected).execute(connection)?;

    Ok(())
}

pub fn import_shapes(
    reader: &mut Reader<File>,
    connection: &mut PgConnection,
) -> Result<(), ProvisionError> {
    info!("Importing shapes");
    let mut collected: Vec<models::Shape> = Vec::with_capacity(SHAPES_CHUNK);

    for record in reader.deserialize::<gtfs::ShapeCsv>() {
        let shape = record?;

        collected.push(models::Shape {
            id: shape.shape_id,
            pt_lat: shape.shape_pt_lat,
            pt_lon: shape.shape_pt_lon,
            pt_geom: Point {
                x: shape.shape_pt_lon,
                y: shape.shape_pt_lat,
                srid: Some(4326),
            },
            pt_sequence: shape.shape_pt_sequence,
        });

        if collected.len() >= collected.capacity() {
            insert_into(shapes).values(&collected).execute(connection)?;
            collected.clear();
        }
    }

    insert_into(shapes).values(collected).execute(connection)?;

    info!("Updating shapes lines");
    // Update shapes lines
    sql_query(
        r"
        INSERT INTO shapes_lines (id, line_geom)
            SELECT id, ST_MakeLine(pt_geom ORDER BY pt_sequence) AS line_geom
            FROM shapes
            GROUP BY id;
        ",
    )
    .execute(connection)?;

    Ok(())
}

pub fn import_calendar(
    reader: &mut Reader<File>,
    connection: &mut PgConnection,
) -> Result<(), ProvisionError> {
    info!("Importing calendar");
    let mut collected: Vec<models::CalendarService> = Vec::with_capacity(CALENDAR_CHUNK);

    for record in reader.deserialize::<gtfs::CalendarServiceCsv>() {
        let service = record?;

        collected.push(models::CalendarService {
            service_id: service.service_id,
            monday: service.monday,
            tuesday: service.tuesday,
            wednesday: service.wednesday,
            thursday: service.thursday,
            friday: service.friday,
            saturday: service.saturday,
            sunday: service.sunday,
            start_date: service.start_date,
            end_date: service.end_date,
        });

        if collected.len() >= collected.capacity() {
            insert_into(calendar_services)
                .values(&collected)
                .execute(connection)?;
            collected.clear();
        }
    }

    insert_into(calendar_services)
        .values(collected)
        .execute(connection)?;

    Ok(())
}

pub fn import_calendar_dates(
    reader: &mut Reader<File>,
    connection: &mut PgConnection,
) -> Result<(), ProvisionError> {
    info!("Importing calendar_dates");
    let mut collected: Vec<models::CalendarException> = Vec::with_capacity(CALENDAR_DATES_CHUNK);

    for record in reader.deserialize::<gtfs::CalendarExceptionCsv>() {
        let exc = record?;

        collected.push(models::CalendarException {
            service_id: exc.service_id,
            exception_date: exc.date,
            exception_type: exc.exception_type,
        });

        if collected.len() >= collected.capacity() {
            insert_into(calendar_exceptions)
                .values(&collected)
                .execute(connection)?;
            collected.clear();
        }
    }

    insert_into(calendar_exceptions)
        .values(collected)
        .execute(connection)?;

    Ok(())
}

pub fn import_trips(
    reader: &mut Reader<File>,
    connection: &mut PgConnection,
) -> Result<(), ProvisionError> {
    info!("Importing trips");
    let mut collected: Vec<models::Trip> = Vec::with_capacity(TRIPS_CHUNK);

    for record in reader.deserialize::<gtfs::TripCsv>() {
        let trip = record?;

        collected.push(models::Trip {
            id: trip.trip_id,
            short_name: trip.trip_short_name,
            direction_id: trip.direction_id,
            block_id: trip.block_id,
            headsign: trip.trip_headsign,
            service_id: trip.service_id,
            route_id: trip.route_id,
            shape_id: trip.shape_id,
        });

        if collected.len() >= collected.capacity() {
            insert_into(trips).values(&collected).execute(connection)?;
            collected.clear();
        }
    }

    insert_into(trips).values(collected).execute(connection)?;

    Ok(())
}

pub fn import_stops_times(
    reader: &mut Reader<File>,
    connection: &mut PgConnection,
) -> Result<(), ProvisionError> {
    info!("Importing stop_times");
    let mut collected: Vec<models::StopTime> = Vec::with_capacity(STOP_TIMES_CHUNK);

    for record in reader.deserialize::<gtfs::StopTimeCsv>() {
        let stop = record?;

        collected.push(models::StopTime {
            trip_id: stop.trip_id,
            arrival_time: stop.arrival_time,
            departure_time: stop.departure_time,
            stop_id: stop.stop_id,
            stop_sequence: stop.stop_sequence,
            pickup_type: stop.pickup_type,
            drop_off_type: stop.drop_off_type,
        });

        if collected.len() >= collected.capacity() {
            insert_into(stop_times)
                .values(&collected)
                .execute(connection)?;
            collected.clear();
        }
    }

    insert_into(stop_times)
        .values(collected)
        .execute(connection)?;

    Ok(())
}

pub fn update_views(connection: &mut PgConnection) -> Result<(), ProvisionError> {
    info!("Updating materialized views");
    diesel::sql_query("REFRESH MATERIALIZED VIEW stop_lines;").execute(connection)?;
    Ok(())
}
