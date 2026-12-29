use actix_web::{HttpResponse, get, post, web};
use uuid::Uuid;

use crate::authz::ability::{AbilityAction, AbilityResource, CurrentAbility};
use crate::errors::{AppError, AppResult};
use crate::models::supplier::{Supplier, NewSupplier};
use crate::repositories::container::AppContainer;

fn map_db_error(error: diesel::result::Error, entity: &str) -> AppError {
    match error {
        diesel::result::Error::NotFound => AppError::NotFound(entity.to_string()),
        other => AppError::Database(other),
    }
}


#[utoipa::path(get, path = "/api/v1/admin/suppliers", tag = "suppliers", responses((status = 200, description = "List of Supplier", body = Vec<Supplier>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/suppliers")]
pub async fn list_suppliers(ability: CurrentAbility, container: web::Data<AppContainer>) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Suppliers)?;
    let items = container.suppliers.all().await.map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(items))
}


#[utoipa::path(get, path = "/api/v1/admin/suppliers/{id}", tag = "suppliers", params(("id" = Uuid, Path, description = "Resource identifier")), responses((status = 200, description = "Supplier found", body = Supplier), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority"), (status = 404, description = "Supplier not found")), security(("bearer_auth" = [])))]
#[get("/suppliers/{id}")]
pub async fn find_supplier(ability: CurrentAbility, container: web::Data<AppContainer>, id: web::Path<Uuid>) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Suppliers)?;
    let item = container.suppliers.find(&id.into_inner()).await.map_err(|e| map_db_error(e, "Supplier"))?;
    Ok(HttpResponse::Ok().json(item))
}


#[utoipa::path(post, path = "/api/v1/admin/suppliers", tag = "suppliers", request_body = NewSupplier, responses((status = 201, description = "Supplier created", body = Supplier), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[post("/suppliers")]
pub async fn create_supplier(ability: CurrentAbility, container: web::Data<AppContainer>, body: web::Json<NewSupplier>) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Create, AbilityResource::Suppliers)?;
    let created = container.suppliers.create(&body.into_inner()).await.map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}


pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(list_suppliers);
    cfg.service(find_supplier);
    cfg.service(create_supplier);
}
