use serde::Serialize;
use tecmap_db::models::{Stop, StopLine};

#[derive(Serialize)]
pub struct StopsDetailsResponse {
    #[serde(flatten)]
    pub stop: Stop,
    pub lines: Vec<StopLine>,
}
