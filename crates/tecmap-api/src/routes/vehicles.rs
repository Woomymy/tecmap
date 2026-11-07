use actix_web::{HttpResponse, Responder, get, web};
use redis::AsyncCommands;
use tecmap_rt_ingestor::enums::RedisKey;
use utoipa_actix_web::{scope, service_config::ServiceConfig};

use crate::{
    errors::{ApiError, ApiErrorResponse},
    model::{
        geojson::PointGeoJsonFeatureCollection,
        responses::CountResponse,
        vehicles::{VehiclePointProperties, fetch_vehicles_in_viewbox},
        viewbox::Viewbox,
    },
};

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(
        scope::scope("/vehicles")
            .service(get_vehicles_in_viewbox)
            .service(get_vehicles_count),
    );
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
        //return Err(ApiError::BadRequest("Viewbox too big").into());
    }

    let vehicles = fetch_vehicles_in_viewbox(&mut connection, &params.into_inner()).await?;

    Ok(HttpResponse::Ok().json(vehicles))
}

/// Get the number of vehicles currently running (in GTFS-RT)
#[utoipa::path(
    responses(
        (status = 200, description = "Number of vehicles currently running", body = CountResponse),
        (status = 500, description = "An internal error occurred", body = ApiErrorResponse)
    ),
    tag = "Vehicles"
)]
#[get("/count")]
pub async fn get_vehicles_count(
    redis: web::Data<redis::aio::ConnectionManager>,
) -> actix_web::Result<impl Responder> {
    let mut connection = redis.get_ref().clone();

    let count: i64 = connection
        .zcard(RedisKey::RtGeoIndex)
        .await
        .map_err(ApiError::from)?;

    Ok(HttpResponse::Ok().json(CountResponse { count }))
}
