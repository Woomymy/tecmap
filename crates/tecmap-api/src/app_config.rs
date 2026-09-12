#[derive(serde::Serialize, serde::Deserialize)]
pub struct AppConfig {
    pub database_url: String,
    pub cors_origin: String,
    pub redis_url: String,
    pub vehicles_url: String,
    pub trip_updates_url: String,
    pub log_filter: String,
    pub static_path: String
}
