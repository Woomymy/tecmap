use actix_web::{HttpResponse, Responder, get, web};
use utoipa_actix_web::{scope, service_config::ServiceConfig};

use crate::{
    errors::{ApiError, ApiErrorResponse},
    model::{
        geojson::PointGeoJsonFeatureCollection,
        vehicles::{VehiclePointProperties, fetch_vehicles_in_viewbox},
        viewbox::Viewbox,
    },
};

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(scope::scope("/vehicles").service(get_vehicles_in_viewbox));
}

/// Gets all the vehicles in a viewbox
#[utoipa::path(
    params(Viewbox),
    responses(
        (status = 200, description = "Vehicles list", body = PointGeoJsonFeatureCollection<VehiclePointProperties>),
        (status = 400, description = "Bad request: Viewbox too big", body = ApiErrorResponse),
        (status = 500, description = "An internal error occurred", body = ApiErrorResponse)
    ),
    tag = "Vehicles"
)]
#[get("")]
pub async fn get_vehicles_in_viewbox(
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
