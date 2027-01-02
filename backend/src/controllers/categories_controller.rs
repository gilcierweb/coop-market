use actix_web::{HttpResponse, get, patch, post, web};
use rust_i18n::t;
use uuid::Uuid;

use crate::authz::ability::{AbilityAction, AbilityResource, CurrentAbility};
use crate::errors::{AppError, AppResult};
use crate::models::category::{Category, NewCategory, UpdateCategory};
use crate::repositories::container::AppContainer;
use crate::utils::pagination::{PaginatedResponse, PaginationParams};

fn map_db_error(error: diesel::result::Error, entity: &str) -> AppError {
    use diesel::result::DatabaseErrorKind;
    // The slug unique index is the only uniqueness rule on categories.
    if let diesel::result::Error::DatabaseError(DatabaseErrorKind::UniqueViolation, _) = &error {
        return AppError::Conflict(t!("admin.categories.validation.slug_taken").into_owned());
    }
    match error {
        diesel::result::Error::NotFound => AppError::NotFound(entity.to_string()),
        other => AppError::Database(other),
    }
}

#[utoipa::path(get, path = "/api/v1/admin/categories", tag = "categories", params(("page" = Option<i64>, Query, description = "Page number (1-based)"), ("per_page" = Option<i64>, Query, description = "Items per page")), responses((status = 200, description = "Paginated list of Category", body = PaginatedResponse<Category>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/categories")]
pub async fn list_categories(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    pagination: web::Query<PaginationParams>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Categories)?;
    let params = pagination.into_inner().validated();
    let items = container
        .categories
        .all()
        .await
        .map_err(AppError::Database)?;
    let total = items.len() as i64;
    let data = items
        .into_iter()
        .skip(params.offset() as usize)
        .take(params.limit() as usize)
        .collect();
    Ok(HttpResponse::Ok().json(PaginatedResponse::new(
        data,
        total,
        params.page,
        params.per_page,
    )))
}

#[utoipa::path(get, path = "/api/v1/admin/categories/{id}", tag = "categories", params(("id" = Uuid, Path, description = "Resource identifier")), responses((status = 200, description = "Category found", body = Category), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority"), (status = 404, description = "Category not found")), security(("bearer_auth" = [])))]
#[get("/categories/{id}")]
pub async fn find_category(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Categories)?;
    let item = container
        .categories
        .find(&id.into_inner())
        .await
        .map_err(|e| map_db_error(e, "Category"))?;
    Ok(HttpResponse::Ok().json(item))
}

#[utoipa::path(post, path = "/api/v1/admin/categories", tag = "categories", request_body = NewCategory, responses((status = 201, description = "Category created", body = Category), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority"), (status = 409, description = "Slug already taken"), (status = 422, description = "Validation error")), security(("bearer_auth" = [])))]
#[post("/categories")]
pub async fn create_category(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    body: web::Json<NewCategory>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Create, AbilityResource::Categories)?;
    let category = body.into_inner().normalized();
    category.validate()?;
    let created = container
        .categories
        .create(&category)
        .await
        .map_err(|e| map_db_error(e, "Category"))?;
    Ok(HttpResponse::Created().json(created))
}

#[utoipa::path(patch, path = "/api/v1/admin/categories/{id}", tag = "categories", params(("id" = Uuid, Path, description = "Category identifier")), request_body = UpdateCategory, responses((status = 200, description = "Category updated", body = Category), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority"), (status = 404, description = "Category not found"), (status = 409, description = "Slug already taken"), (status = 422, description = "Validation error")), security(("bearer_auth" = [])))]
#[patch("/categories/{id}")]
pub async fn update_category(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    id: web::Path<Uuid>,
    body: web::Json<UpdateCategory>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Update, AbilityResource::Categories)?;
    let category = body.into_inner().normalized();
    category.validate()?;
    let updated = container
        .categories
        .update(&id.into_inner(), &category)
        .await
        .map_err(|e| map_db_error(e, "Category"))?;
    Ok(HttpResponse::Ok().json(updated))
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(list_categories);
    cfg.service(find_category);
    cfg.service(create_category);
    cfg.service(update_category);
}
