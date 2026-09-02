
#[derive(thiserror::Error, Debug)]
pub enum ProvisionError {
    #[error("Dot env loading error")]
    DotEnvError(#[from] dotenvy::Error),
    #[error("Database connection error")]
    DbConnError(#[from] diesel::ConnectionError),
    #[error("Database query error")]
    DbExecutionError(#[from] diesel::result::Error),
    #[error("Dataase migration error: {0}")]
    DbMigrationError(String),
    #[error("CSV parse error")]
    CsvError(#[from] csv::Error),
    #[error("I/O Error")]
    IoError(#[from] std::io::Error),
    #[error("HTTP Error")]
    HttpError(#[from] reqwest::Error),
    #[error("Zip Archive Error")]
    ZipError(#[from] async_zip::error::ZipError),
    #[error("GTFS Feed Error: {0}")]
    GtfsFeedError(&'static str)
}