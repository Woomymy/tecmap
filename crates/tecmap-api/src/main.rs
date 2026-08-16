use tecmap_api::routes;
use actix_cors::Cors;
use actix_web::{App, HttpServer, web};
use diesel::{PgConnection, r2d2};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenvy::dotenv().unwrap();

    let db_url = std::env::var("DATABASE_URL").unwrap();
    let cm = r2d2::ConnectionManager::<PgConnection>::new(&db_url);
    let pool = r2d2::Pool::builder()
        .build(cm)
        .expect("Database URL invalid");

    HttpServer::new(move || {
        App::new()
            .wrap(Cors::permissive())
            .app_data(web::Data::new(pool.clone()))
            .configure(routes::base::config)
            .configure(routes::stops::config)
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}
