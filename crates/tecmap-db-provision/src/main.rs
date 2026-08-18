use diesel::{Connection, PgConnection};
use std::env;

mod utils;
mod import;

use utils::error::Error;

use crate::import::{import_agencies, import_calendar, import_calendar_dates, import_routes, import_shapes, import_stops, import_stops_times, import_trips};

fn main() -> Result<(), Error> {
    dotenvy::dotenv()?;
    let db_url = env::var("DATABASE_URL").unwrap_or(String::from(""));
    let mut connection = PgConnection::establish(&db_url)?;
    let mut args = env::args();

    let Some(csv_type) = args.nth(1) else { return Err(Error::InvalidUsage) };
    let Some(csv_path) = args.next() else { return Err(Error::InvalidUsage) };
    
    let mut reader = csv::ReaderBuilder::new()
        .flexible(true)
        .trim(csv::Trim::All)
        .from_path(csv_path)?;

    connection.transaction::<(), Error, _>(move |connection| {
        match csv_type.as_str() {
            "stops" => import_stops(&mut reader, connection),
            "agency" => import_agencies(&mut reader, connection),
            "routes" => import_routes(&mut reader, connection),
            "shapes" => import_shapes(&mut reader, connection),
            "calendar" => import_calendar(&mut reader, connection),
            "calendar_dates" => import_calendar_dates(&mut reader, connection),
            "trips" => import_trips(&mut reader, connection),
            "stop_times" => import_stops_times(&mut reader, connection),
            _ => Err(Error::InvalidUsage)
        }
    })?;

    Ok(())
}
