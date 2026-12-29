use actix_web::{HttpResponse, get, post, web};
use uuid::Uuid;

use crate::authz::ability::{AbilityAction, AbilityResource, CurrentAbility};
use crate::errors::{AppError, AppResult};
use crate::models::unit::{Unit, NewUnit};
use crate::repositories::container::AppContainer;

fn map_db_error(error: diesel::result::Error, entity: &str) -> AppError {
    match error {
        diesel::result::Error::NotFound => AppError::NotFound(entity.to_string()),
        other => AppError::Database(other),
    }
}


#[utoipa::path(get, path = "/api/v1/admin/units", tag = "units", responses((status = 200, description = "List of Unit", body = Vec<Unit>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/units")]
pub async fn list_units(ability: CurrentAbility, container: web::Data<AppContainer>) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Units)?;
    let items = container.units.all().await.map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(items))
}


#[utoipa::path(get, path = "/api/v1/admin/units/{id}", tag = "units", params(("id" = Uuid, Path, description = "Resource identifier")), responses((status = 200, description = "Unit found", body = Unit), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority"), (status = 404, description = "Unit not found")), security(("bearer_auth" = [])))]
#[get("/units/{id}")]
pub async fn find_unit(ability: CurrentAbility, container: web::Data<AppContainer>, id: web::Path<Uuid>) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Units)?;
    let item = container.units.find(&id.into_inner()).await.map_err(|e| map_db_error(e, "Unit"))?;
    Ok(HttpResponse::Ok().json(item))
}


#[utoipa::path(post, path = "/api/v1/admin/units", tag = "units", request_body = NewUnit, responses((status = 201, description = "Unit created", body = Unit), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[post("/units")]
pub async fn create_unit(ability: CurrentAbility, container: web::Data<AppContainer>, body: web::Json<NewUnit>) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Create, AbilityResource::Units)?;
    let created = container.units.create(&body.into_inner()).await.map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}


pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(list_units);
    cfg.service(find_unit);
    cfg.service(create_unit);
}
