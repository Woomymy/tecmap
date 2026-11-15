#![allow(clippy::wildcard_imports)] // Allow it for Diesel DSL

use diesel::dsl::insert_into;
use diesel::{Connection, OptionalExtension, PgConnection, RunQueryDsl, SelectableHelper};
use diesel::{prelude::*, update};
use diesel_migrations::MigrationHarness;
use sloggrs::info;
use std::{env, path};
use tecmap_db::MIGRATIONS;
use tecmap_db::models::FeedInfo;
use tecmap_db::schema::feed_info as feed_info_table;
use tecmap_db::schema::feed_info::dsl::feed_info;
use tokio::fs;

mod import;
mod utils;

use crate::import::{
    import_agencies, import_calendar, import_calendar_dates, import_routes, import_shapes,
    import_stops, import_stops_times, import_trips, update_views,
};
use crate::utils::csv::make_csv_reader;
use crate::utils::error::ProvisionError;

#[tokio::main]
async fn main() -> Result<(), ProvisionError> {
    sloggrs::init!();

    let db_url = env::var("DATABASE_URL").unwrap_or_else(|_| String::new());
    let mut connection = PgConnection::establish(&db_url)?;
    let mut args = env::args();

    let file: fs::File;

    info!("Running database migrations...");
    connection
        .run_pending_migrations(MIGRATIONS)
        .map_err(|e| ProvisionError::DbMigration(e.to_string()))?;

    // Use the provided zip file
    if let Some(zip_path) = args.nth(1) {
        println!("[INFO] Using provided ZIP file...");

        file = fs::File::open(path::Path::new(&zip_path)).await?;
    } else {
        // Download from tec-gtfs-enhanced GTFS
        file = utils::download::download_gtfs_zip_from_gh().await?;
    }

    let (extract_dir_path, feed_version) = utils::process::unzip_file(file).await?;
    let feed_version_clone = feed_version.clone();

    let feed_version_in_db = feed_info_table::table
        .select(FeedInfo::as_select())
        .get_result(&mut connection)
        .optional()?
        .unwrap_or_else(|| FeedInfo {
            feed_start_date: String::from("0"),
        });

    info!(
        "Found feed version {} in database",
        feed_version_in_db.feed_start_date
    );

    let force = std::env::var("FORCE_PROVISION").is_ok_and(|v| v.eq_ignore_ascii_case("true"));
    if feed_version == feed_version_in_db.feed_start_date && !force {
        info!("Both feeds have same version, skipping update");
        return Ok(());
    }

    info!("Preparing db transaction...");

    connection.transaction::<(), ProvisionError, _>(move |connection| {
        info!("Truncating tables ...");
        diesel::sql_query(
            "TRUNCATE TABLE stop_times, trips, calendar_exceptions, calendar_services, shapes, shapes_lines, routes, agencies, stops RESTART IDENTITY CASCADE;"
        ).execute(connection)?;

        import_stops(&mut make_csv_reader(extract_dir_path.join("stops.txt"))?, connection)?;
        import_agencies(&mut make_csv_reader(extract_dir_path.join("agency.txt"))?, connection)?;
        import_routes(&mut make_csv_reader(extract_dir_path.join("routes.txt"))?, connection)?;
        import_shapes(&mut make_csv_reader(extract_dir_path.join("shapes.txt"))?, connection)?;
        import_calendar(&mut make_csv_reader(extract_dir_path.join("calendar.txt"))?, connection)?;
        import_calendar_dates(&mut make_csv_reader(extract_dir_path.join("calendar_dates.txt"))?, connection)?;
        import_trips(&mut make_csv_reader(extract_dir_path.join("trips.txt"))?, connection)?;
        import_stops_times(&mut make_csv_reader(extract_dir_path.join("stop_times.txt"))?, connection)?;

        update_views(connection)?;

        // Update feed version
        info!("Updating feed version");
        if feed_version_in_db.feed_start_date == "0" {
            // No feed version found
            insert_into(feed_info)
                .values(feed_info_table::feed_start_date.eq(&feed_version))
                .execute(connection)?;
        } else {
            update(feed_info)
                .filter(feed_info_table::feed_start_date.eq(feed_version_in_db.feed_start_date))
                .set(feed_info_table::feed_start_date.eq(&feed_version))
                .execute(connection)?;
        }

        Ok(())
    })?;

    info!(
        "Finished importing everything, new version: {} !",
        &feed_version_clone
    );

    Ok(())
}
