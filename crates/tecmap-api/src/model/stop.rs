use serde::Serialize;
use tecmap_db::models::{Stop, StopLine};
use utoipa::ToSchema;

/// Stop details
#[derive(Serialize, ToSchema)]
pub struct StopsDetailsResponse {
    #[serde(flatten)]
    pub stop: Stop,
    /// The list of lines passing at a stop
    pub lines: Vec<StopLine>,
}

#[derive(Serialize, ToSchema)]
pub struct StopPointProperties {
    /// The GTFS id of the stop
    #[schema(example = "H1ms290a")]
    pub id: String,
}
