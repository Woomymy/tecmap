use actix_web::{HttpResponse, ResponseError, http::{StatusCode, header::ContentType}};
use serde_json::json;

#[derive(thiserror::Error, Debug)]
pub enum ApiError {
    #[error("{0} not found")]
    NotFound(&'static str),
    #[error("Database error: {0}")]
    DbTransaction(#[from] diesel::result::Error),
    #[error("Database pool error: {0}")]
    DbPool(#[from] diesel::r2d2::PoolError)
}

impl ResponseError for ApiError {
    fn error_response(&self) -> actix_web::HttpResponse<actix_web::body::BoxBody> {
        let message = match *self {
            ApiError::DbPool(_) | ApiError::DbTransaction(_) => {
                "Une erreur interne est survenue".to_string()
            },
            ApiError::NotFound(_) => {
                self.to_string()
            }
        };

        HttpResponse::build(self.status_code())
            .insert_header(ContentType::html())
            .json(json!({
                "error": true,
                "message": message
            }))
    }

    fn status_code(&self) -> actix_web::http::StatusCode {
        match *self {
            ApiError::DbTransaction(_) => StatusCode::INTERNAL_SERVER_ERROR,
            ApiError::DbPool(_) => StatusCode::INTERNAL_SERVER_ERROR,
            ApiError::NotFound(_) => StatusCode::NOT_FOUND
        }
    }
}
