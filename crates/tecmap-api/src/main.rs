use std::{env, fs, io};

use actix_cors::Cors;
use actix_web::{App, HttpServer, web};
use diesel::{PgConnection, r2d2};
use tecmap_api::{
    app_config::AppConfig,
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

const AUTO_PROVISION_PATH: &'static str = "/usr/bin/tecmap-db-provision";

#[derive(OpenApi)]
#[openapi(info(title = "TECMap API", description = "Hello"))]
struct Api;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let mut args = env::args();

    let Some(config_path) = args.nth(1) else {
        eprintln!("Specify the config file path");
        std::process::exit(1);
    };

    let file = fs::File::open(config_path)?;
    let reader = io::BufReader::new(file);
    let config: AppConfig = serde_json::from_reader(reader)?;

    tracing_subscriber::fmt()
        .with_env_filter(&config.log_filter)
        .init();

    let (tx, _) = broadcast::channel::<IngestorMessage>(16);

    let cm = r2d2::ConnectionManager::<PgConnection>::new(&config.database_url);
    let pool = r2d2::Pool::builder()
        .build(cm)
        .expect("Database URL invalid");

    let redis_client = redis::Client::open(config.redis_url).unwrap();
    let redis_cm = redis::aio::ConnectionManager::new(redis_client)
        .await
        .unwrap();

    info!("Starting workers and server");

    tokio::spawn(start_provision_thread(AUTO_PROVISION_PATH));

    tokio::spawn(start_gtfs_rt_ingestor_worker(
        redis_cm.clone(),
        pool.clone(),
        tx.clone(),
        config.vehicles_url,
        8,
    ));

    tokio::spawn(start_gtfs_rt_ingestor_worker(
        redis_cm.clone(),
        pool.clone(),
        tx.clone(),
        config.trip_updates_url,
        8,
    ));

    HttpServer::new(move || {
        let cors = Cors::default()
            .allowed_methods(vec!["GET"])
            .allowed_origin(&config.cors_origin)
            .max_age(3600);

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
