use actix_cors::Cors;
use actix_files::Files;
use actix_web::{App, HttpServer, web};
use diesel::{PgConnection, r2d2};
use tecmap_api::routes::{self, ws};
use tecmap_rt_ingestor::{enums::IngestorMessage, start_gtfs_rt_ingestor_worker};
use tokio::sync::broadcast;
use tracing::info;
use tracing_actix_web::TracingLogger;
use utoipa::OpenApi;
use utoipa_actix_web::AppExt;
use utoipa_swagger_ui::SwaggerUi;

#[derive(OpenApi)]
#[openapi(info(
    title = "TECMap API",
    description = "Hello"
))]
struct Api;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter("info,actix_web=info,tracing_actix_web=info")
        // Uncomment to enable http requests logging
        //    .with_span_events(FmtSpan::CLOSE)
        .init();

    let (tx, _) = broadcast::channel::<IngestorMessage>(16);

    let db_url = std::env::var("DATABASE_URL").unwrap();
    let cm = r2d2::ConnectionManager::<PgConnection>::new(&db_url);
    let pool = r2d2::Pool::builder()
        .build(cm)
        .expect("Database URL invalid");

    let rd_url = std::env::var("REDIS_URL").unwrap();
    let redis_client = redis::Client::open(rd_url).unwrap();
    let redis_cm = redis::aio::ConnectionManager::new(redis_client)
        .await
        .unwrap();

    let cors_origin = std::env::var("CORS_ORIGIN").expect("No CORS origin provided");

    let static_path = std::env::var("STATIC_PATH").unwrap_or(String::from("static"));

    info!("Starting workers and server");

    tokio::spawn(start_gtfs_rt_ingestor_worker(
        redis_cm.clone(),
        pool.clone(),
        tx.clone(),
        std::env::var("GTFS_RT_VEHICLES_URL").unwrap(),
        8,
    ));

    tokio::spawn(start_gtfs_rt_ingestor_worker(
        redis_cm.clone(),
        pool.clone(),
        tx.clone(),
        std::env::var("GTFS_RT_TRIP_UPDATES_URL").unwrap(),
        8,
    ));

    HttpServer::new(move || {
        let cors = Cors::default()
            .allowed_methods(vec!["GET"])
            .allowed_origin(&cors_origin)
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
                    .service(ws::vehicles_positions_websocket),
            )
            .openapi_service(|api| {
                SwaggerUi::new("/swagger-ui/{_:.*}").url("/api-doc/openapi.json", api)
            })
            .into_app()
            .service(Files::new("/", &static_path).index_file("index.html"))
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}
