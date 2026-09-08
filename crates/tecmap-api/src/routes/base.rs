use actix_web::{HttpResponse, Responder, get};
use utoipa_actix_web::service_config::ServiceConfig;

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(ping);
}

/// Check if the API responds
#[utoipa::path(
    responses(
        (status = 200, description = "The API received the ping request", body = String, example = "pong")
    )
)]
#[get("/")]
async fn ping() -> impl Responder {
    HttpResponse::Ok().body("pong")
}
