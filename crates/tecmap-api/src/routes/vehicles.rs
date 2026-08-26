use actix_web::{HttpResponse, get, web};

use crate::{model::{vehicles::fetch_vehicles_in_viewbox, viewbox::Viewbox}};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(web::scope("/vehicles").service(at));
}

#[get("/at")]
pub async fn at(
    params: web::Query<Viewbox>,
    redis: web::Data<redis::aio::ConnectionManager>,
) -> actix_web::Result<HttpResponse> {
    let mut connection = redis.get_ref().clone();

    let vehicles = fetch_vehicles_in_viewbox(&mut connection, &params.into_inner()).await?;

    Ok(HttpResponse::Ok().json(vehicles))
}
