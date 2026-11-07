use actix_web::{HttpResponse, Responder, get, web};
use diesel::{QueryDsl, RunQueryDsl};
use tecmap_common::DbPool;
use utoipa_actix_web::{scope, service_config::ServiceConfig};

use crate::{
    errors::{ApiError, ApiErrorResponse},
    model::responses::CountResponse,
};

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(scope::scope("/routes").service(get_routes_count));
}

/// Get the number of routes (in static GTFS)
#[utoipa::path(
    responses(
        (status = 200, description = "Number of routes in database", body = CountResponse),
        (status = 500, description = "An internal error occurred", body = ApiErrorResponse)
    ),
    tag = "Routes"
)]
#[get("/count")]
pub async fn get_routes_count(pool: web::Data<DbPool>) -> actix_web::Result<impl Responder> {
    let count = web::block(move || -> Result<i64, ApiError> {
        let mut connection = pool.get().map_err(ApiError::DbPool)?;
        tecmap_db::schema::routes::table
            .count()
            .get_result::<i64>(&mut connection)
            .map_err(ApiError::DbTransaction)
    })
    .await??;

    Ok(HttpResponse::Ok().json(CountResponse { count }))
}
