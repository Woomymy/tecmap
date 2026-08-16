use diesel::{Connection, PgConnection, RunQueryDsl, dsl::insert_into, sql_query};
use postgis_diesel::types::Point;
use std::env;
use tecmap_db::schema::stops::dsl::*;

mod utils;
use utils::error::Error;
use crate::utils::gtfs_model as gtfs;
use tecmap_db::models as db;

// Estimated size of a chunk (insertion limit), 65535 values divided by 11 columns
const CHUNK: usize = 65535 / 11;

fn main() -> Result<(), Error> {
    dotenvy::dotenv()?;
    let db_url = env::var("DATABASE_URL").unwrap_or(String::from(""));
    let mut connection = PgConnection::establish(&db_url)?;

    let Some(stops_path) = env::args().nth(1) else { return Err(Error::InvalidUsage) };

    let mut reader = csv::ReaderBuilder::new()
        .flexible(true)
        .trim(csv::Trim::All)
        .from_path(stops_path)?;

    let mut new_stops: Vec<db::NewStop> = Vec::with_capacity(CHUNK);

    connection.transaction::<(), Error, _>(|connection| {
        // Wait for the full transaction to finish before checking foreign keys (for parent stations)
        sql_query("SET CONSTRAINTS stops_parent_station_fkey DEFERRED")
            .execute(connection)?;

        for record in reader.deserialize::<gtfs::StopCsv>() {
            let stop = record?;

            let point: Option<Point> = if let Some(latitude) = stop.stop_lat
                && let Some(longitude) = stop.stop_lon {
                Some(Point {
                    x: longitude,
                    y: latitude,
                    srid: Some(4326),
                })
            } else {
                None
            };

            new_stops.push(db::NewStop {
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
            });

            if new_stops.len() >= new_stops.capacity() {
                insert_into(stops)
                    .values(&new_stops)
                    .execute(connection)?;
                new_stops.clear();
            }
        }

        println!("Importing {} stops", new_stops.len());

        insert_into(stops)
            .values(new_stops)
            .execute(connection)?;
    
        Ok(())
    })?;

    Ok(())
}
