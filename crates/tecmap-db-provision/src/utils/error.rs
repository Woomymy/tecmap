
#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("Invalid Usage. Usage: db-provision <agency|stops|routes> <.txt path>")]
    InvalidUsage,
    #[error("Dot env loading error")]
    DotEnvError(#[from] dotenvy::Error),
    #[error("Database connection error")]
    DbConnError(#[from] diesel::ConnectionError),
    #[error("Database query error")]
    DbExecutionError(#[from] diesel::result::Error),
    #[error("CSV parse error")]
    CsvError(#[from] csv::Error)
}