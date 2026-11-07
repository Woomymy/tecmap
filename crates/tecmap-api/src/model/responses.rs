use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
pub struct CountResponse {
    /// Number of items in the database
    #[schema(example = 42)]
    pub count: i64,
}
