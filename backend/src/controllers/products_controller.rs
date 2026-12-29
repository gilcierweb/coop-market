use actix_web::{HttpResponse, get, post, web};
use uuid::Uuid;

use crate::authz::ability::{AbilityAction, AbilityResource, CurrentAbility};
use crate::errors::{AppError, AppResult};
use crate::models::product::{Product, NewProduct};
use crate::repositories::container::AppContainer;

fn map_db_error(error: diesel::result::Error, entity: &str) -> AppError {
    match error {
        diesel::result::Error::NotFound => AppError::NotFound(entity.to_string()),
        other => AppError::Database(other),
    }
}


#[utoipa::path(get, path = "/api/v1/admin/units/{unit_id}/products", tag = "products", params(("unit_id" = Uuid, Path, description = "Parent identifier")), responses((status = 200, description = "List of Product", body = Vec<Product>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/units/{unit_id}/products")]
pub async fn list_products_by_unit(ability: CurrentAbility, container: web::Data<AppContainer>, unit_id: web::Path<Uuid>) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Products)?;
    let items = container.products.list_by_unit_id(&unit_id.into_inner()).await.map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(items))
}


#[utoipa::path(get, path = "/api/v1/admin/products/{id}", tag = "products", params(("id" = Uuid, Path, description = "Resource identifier")), responses((status = 200, description = "Product found", body = Product), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority"), (status = 404, description = "Product not found")), security(("bearer_auth" = [])))]
#[get("/products/{id}")]
pub async fn find_product(ability: CurrentAbility, container: web::Data<AppContainer>, id: web::Path<Uuid>) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Products)?;
    let item = container.products.find(&id.into_inner()).await.map_err(|e| map_db_error(e, "Product"))?;
    Ok(HttpResponse::Ok().json(item))
}


#[utoipa::path(post, path = "/api/v1/admin/products", tag = "products", request_body = NewProduct, responses((status = 201, description = "Product created", body = Product), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[post("/products")]
pub async fn create_product(ability: CurrentAbility, container: web::Data<AppContainer>, body: web::Json<NewProduct>) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Create, AbilityResource::Products)?;
    let created = container.products.create(&body.into_inner()).await.map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}


pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(list_products_by_unit);
    cfg.service(find_product);
    cfg.service(create_product);
}
