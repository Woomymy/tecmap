use actix_web::{HttpResponse, Responder, get, web};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(ping);
}

#[get("/")]
async fn ping() -> impl Responder {
    HttpResponse::Ok().body("pong")
}
