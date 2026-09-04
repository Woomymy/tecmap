#[derive(thiserror::Error, Debug)]
pub enum ProvisionError {
    #[error("Database connection error: {0}")]
    DbConn(#[from] diesel::ConnectionError),
    #[error("Database query error: {0}")]
    DbExecution(#[from] diesel::result::Error),
    #[error("Dataase migration error: {0}")]
    DbMigration(String),
    #[error("CSV parse error: {0}")]
    Csv(#[from] csv::Error),
    #[error("I/O Error: {0}")]
    Io(#[from] std::io::Error),
    #[error("HTTP Error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("Zip Archive Error: {0}")]
    Zip(#[from] async_zip::error::ZipError),
    #[error("GTFS Feed Error: {0}")]
    GtfsFeed(&'static str),
}
