use std::{env, str::FromStr};

use actix_cors::Cors;
use actix_web::{App, HttpServer, web};
use diesel::{PgConnection, r2d2};
use tecmap_api::{
    errors::ConfigError,
    routes::{self, ws},
};
use tecmap_db_provision::start_provision_thread;
use tecmap_rt_ingestor::{enums::IngestorMessage, start_gtfs_rt_ingestor_worker};
use tokio::sync::broadcast;
use tracing::info;
use tracing_actix_web::TracingLogger;
use utoipa::OpenApi;
use utoipa_actix_web::AppExt;
use utoipa_swagger_ui::SwaggerUi;

#[derive(OpenApi)]
#[openapi(info(title = "TECMap API", description = "Hello"))]
struct Api;

///
/// # Errors
///
/// - The variable is not present
/// - The variable is empty, not parsable or UTF-8
///
pub fn from_env_var<T: FromStr>(
    key: &'static str,
    default: Option<&str>,
) -> Result<T, ConfigError> {
    let raw = match env::var(key) {
        Ok(v) if !v.is_empty() => Ok(v),
        Err(env::VarError::NotPresent) | Ok(_) => {
            default.map_or(Err(ConfigError::Missing(key)), |def| Ok(def.to_owned()))
        }
        Err(env::VarError::NotUnicode(_)) => Err(ConfigError::Invalid(key)),
    }?;

    raw.parse().map_err(|_| ConfigError::Invalid(key))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let redis_url: String = from_env_var("REDIS_URL", None)?;
    let database_url: String = from_env_var("DATABASE_URL", None)?;
    let trips_url: String = from_env_var("TECMAP_TRIPS_URL", None)?;
    let vehicles_url: String = from_env_var("TECMAP_VEHICLES_URL", None)?;
    let provision_bin_path: String = from_env_var(
        "TECMAP_PROVISION_PATH",
        Some("/usr/bin/tecmap-db-provision"),
    )?;
    let log_filter: String = from_env_var("TECMAP_LOG_FILTER", Some("info"))?;
    let cors_origins_string: String = from_env_var("TECMAP_ALLOWED_ORIGINS", Some(""))?;

    tracing_subscriber::fmt().with_env_filter(log_filter).init();

    let (tx, _) = broadcast::channel::<IngestorMessage>(16);

    let cm = r2d2::ConnectionManager::<PgConnection>::new(&database_url);
    let pool = r2d2::Pool::builder()
        .build(cm)
        .expect("Database URL invalid");

    let redis_client = redis::Client::open(redis_url).unwrap();
    let redis_cm = redis::aio::ConnectionManager::new(redis_client)
        .await
        .unwrap();

    info!("Starting workers and server");

    tokio::spawn(start_provision_thread(provision_bin_path));

    tokio::spawn(start_gtfs_rt_ingestor_worker(
        redis_cm.clone(),
        pool.clone(),
        tx.clone(),
        vehicles_url,
        8,
    ));

    tokio::spawn(start_gtfs_rt_ingestor_worker(
        redis_cm.clone(),
        pool.clone(),
        tx.clone(),
        trips_url,
        8,
    ));

    HttpServer::new(move || {
        let mut cors = Cors::default().allowed_methods(vec!["GET"]).max_age(3600);

        for origin in cors_origins_string.split(',') {
            if !origin.is_empty() {
                cors = cors.allowed_origin(origin);
            }
        }

        App::new()
            .wrap(cors)
            .wrap(TracingLogger::default())
            .into_utoipa_app()
            .openapi(Api::openapi())
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(redis_cm.clone()))
            .app_data(web::Data::new(tx.clone()))
            .service(
                utoipa_actix_web::scope("/api/v1")
                    .configure(routes::base::config)
                    .configure(routes::stops::config)
                    .configure(routes::vehicles::config)
                    .configure(routes::trips::config)
                    .configure(routes::routes::config)
                    .service(ws::vehicles_positions_websocket),
            )
            .openapi_service(|api| {
                SwaggerUi::new("/swagger-ui/{_:.*}").url("/api-doc/openapi.json", api)
            })
            .into_app()
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}
