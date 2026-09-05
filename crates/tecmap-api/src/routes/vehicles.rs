use actix_web::{HttpResponse, Responder, get, web};

use crate::{
    errors::ApiError,
    model::{vehicles::fetch_vehicles_in_viewbox, viewbox::Viewbox},
};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(web::scope("/vehicles").service(at));
}

#[get("")]
pub async fn at(
    params: web::Query<Viewbox>,
    redis: web::Data<redis::aio::ConnectionManager>,
) -> actix_web::Result<impl Responder> {
    let mut connection = redis.get_ref().clone();

    if !params.fits_in(&Viewbox::belgium()) {
        return Err(ApiError::BadRequest("Viewbox too big").into());
    }

    let vehicles = fetch_vehicles_in_viewbox(&mut connection, &params.into_inner()).await?;

    Ok(HttpResponse::Ok().json(vehicles))
}
