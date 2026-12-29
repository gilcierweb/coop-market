use actix_web::{HttpResponse, get, post, web};
use uuid::Uuid;

use crate::authz::ability::{AbilityAction, AbilityResource, CurrentAbility};
use crate::errors::{AppError, AppResult};
use crate::models::category::{Category, NewCategory};
use crate::repositories::container::AppContainer;

fn map_db_error(error: diesel::result::Error, entity: &str) -> AppError {
    match error {
        diesel::result::Error::NotFound => AppError::NotFound(entity.to_string()),
        other => AppError::Database(other),
    }
}


#[utoipa::path(get, path = "/api/v1/admin/categories", tag = "categories", responses((status = 200, description = "List of Category", body = Vec<Category>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/categories")]
pub async fn list_categories(ability: CurrentAbility, container: web::Data<AppContainer>) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Categories)?;
    let items = container.categories.all().await.map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(items))
}


#[utoipa::path(get, path = "/api/v1/admin/categories/{id}", tag = "categories", params(("id" = Uuid, Path, description = "Resource identifier")), responses((status = 200, description = "Category found", body = Category), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority"), (status = 404, description = "Category not found")), security(("bearer_auth" = [])))]
#[get("/categories/{id}")]
pub async fn find_category(ability: CurrentAbility, container: web::Data<AppContainer>, id: web::Path<Uuid>) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Categories)?;
    let item = container.categories.find(&id.into_inner()).await.map_err(|e| map_db_error(e, "Category"))?;
    Ok(HttpResponse::Ok().json(item))
}


#[utoipa::path(post, path = "/api/v1/admin/categories", tag = "categories", request_body = NewCategory, responses((status = 201, description = "Category created", body = Category), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[post("/categories")]
pub async fn create_category(ability: CurrentAbility, container: web::Data<AppContainer>, body: web::Json<NewCategory>) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Create, AbilityResource::Categories)?;
    let created = container.categories.create(&body.into_inner()).await.map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}


pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(list_categories);
    cfg.service(find_category);
    cfg.service(create_category);
}
