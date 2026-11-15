use actix_web::{
    HttpResponse, ResponseError,
    http::{StatusCode, header::ContentType},
};
use diesel::result::Error as DieselError;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("Missing environment variable: {0}")]
    Missing(&'static str),
    #[error("Invalid value for environment variable {0}")]
    Invalid(&'static str),
}

impl From<ConfigError> for std::io::Error {
    fn from(value: ConfigError) -> Self {
        Self::other(value.to_string())
    }
}

#[derive(ToSchema, Serialize)]
pub struct ApiErrorResponse {
    error: bool,
    message: String,
}

#[derive(thiserror::Error, Debug)]
pub enum ApiError {
    #[error("{0} not found")]
    NotFound(&'static str),
    #[error("Bad request: {0}")]
    BadRequest(&'static str),
    #[error("Database error: {0}")]
    DbTransaction(#[from] DieselError),
    #[error("Database pool error: {0}")]
    DbPool(#[from] diesel::r2d2::PoolError),
    #[error("Redis error: {0}")]
    RedisError(#[from] redis::RedisError),
    #[error("Serde error: {0}")]
    SerdeError(#[from] serde_json::Error),
}

impl ResponseError for ApiError {
    fn error_response(&self) -> actix_web::HttpResponse<actix_web::body::BoxBody> {
        let message = match *self {
            Self::DbPool(_)
            | Self::DbTransaction(_)
            | Self::RedisError(_)
            | Self::SerdeError(_) => "Une erreur interne est survenue".to_string(),
            Self::NotFound(_) | Self::BadRequest(_) => self.to_string(),
        };

        eprintln!("{}", *self);

        HttpResponse::build(self.status_code())
            .insert_header(ContentType::html())
            .json(ApiErrorResponse {
                error: true,
                message,
            })
    }

    fn status_code(&self) -> actix_web::http::StatusCode {
        match *self {
            Self::DbTransaction(_)
            | Self::DbPool(_)
            | Self::RedisError(_)
            | Self::SerdeError(_)
            | Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::BadRequest(_) => StatusCode::BAD_REQUEST,
        }
    }
}

/// Adds a "context" (e.g targeted table) to diesel errors
#[derive(Debug)]
pub struct DbError(pub diesel::result::Error, pub &'static str);

impl From<DbError> for ApiError {
    fn from(DbError(err, context): DbError) -> Self {
        match err {
            DieselError::NotFound => Self::NotFound(context),
            _ => Self::DbTransaction(err),
        }
    }
}

/// Utilities to improve diesel error messages
///
/// `with_context`: Converts to a `DbError`
pub trait DieselResultExt<T> {
    /// Adds a "context" (pointed resources) for table errors
    ///
    /// # Errors
    ///
    /// None
    fn with_context(self, context: &'static str) -> Result<T, DbError>;
}

impl<T> DieselResultExt<T> for Result<T, DieselError> {
    fn with_context(self, context: &'static str) -> Result<T, DbError> {
        self.map_err(|e| DbError(e, context))
    }
}
