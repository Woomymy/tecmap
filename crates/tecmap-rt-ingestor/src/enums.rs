#[derive(thiserror::Error, Debug)]
pub enum IngestorError {
    #[error("Redis communication error: {0}")]
    RedisError(#[from] redis::RedisError),
    #[error("Database connection error: {0}")]
    DbError(#[from] diesel::result::Error),
}

#[derive(Debug, Clone)]
pub enum IngestorMessage {
    VehiclePositionsUpdated,
}
