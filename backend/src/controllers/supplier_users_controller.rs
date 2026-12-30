use actix_web::{HttpResponse, get, post, web};
use uuid::Uuid;

use crate::authz::ability::{AbilityAction, AbilityResource, CurrentAbility};
use crate::errors::{AppError, AppResult};
use crate::models::supplier_user::{NewSupplierUser, SupplierUser};
use crate::repositories::container::AppContainer;
use crate::utils::pagination::{PaginatedResponse, PaginationParams};

fn map_db_error(error: diesel::result::Error, entity: &str) -> AppError {
    match error {
        diesel::result::Error::NotFound => AppError::NotFound(entity.to_string()),
        other => AppError::Database(other),
    }
}

#[utoipa::path(get, path = "/api/v1/admin/users/{user_id}/supplier-users", tag = "supplier_users", params(("user_id" = Uuid, Path, description = "Parent identifier")), responses((status = 200, description = "List of SupplierUser", body = Option<SupplierUser>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/users/{user_id}/supplier-users")]
pub async fn find_supplier_user_by_user(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    user_id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::SupplierUsers)?;
    let items = container
        .supplier_users
        .find_by_user_id(&user_id.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(items))
}

#[utoipa::path(get, path = "/api/v1/admin/supplier-users/{id}", tag = "supplier_users", params(("id" = Uuid, Path, description = "Resource identifier")), responses((status = 200, description = "SupplierUser found", body = SupplierUser), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority"), (status = 404, description = "SupplierUser not found")), security(("bearer_auth" = [])))]
#[get("/supplier-users/{id}")]
pub async fn find_supplier_user(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::SupplierUsers)?;
    let item = container
        .supplier_users
        .find(&id.into_inner())
        .await
        .map_err(|e| map_db_error(e, "SupplierUser"))?;
    Ok(HttpResponse::Ok().json(item))
}

#[utoipa::path(post, path = "/api/v1/admin/supplier-users", tag = "supplier_users", request_body = NewSupplierUser, responses((status = 201, description = "SupplierUser created", body = SupplierUser), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[post("/supplier-users")]
pub async fn create_supplier_user(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    body: web::Json<NewSupplierUser>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Create, AbilityResource::SupplierUsers)?;
    let created = container
        .supplier_users
        .create(&body.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}

#[utoipa::path(get, path = "/api/v1/admin/supplier-users", tag = "supplier_users", params(("page" = Option<i64>, Query, description = "Page number (1-based)"), ("per_page" = Option<i64>, Query, description = "Items per page")), responses((status = 200, description = "Paginated list of SupplierUser", body = PaginatedResponse<SupplierUser>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/supplier-users")]
pub async fn list_supplier_users(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    pagination: web::Query<PaginationParams>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::SupplierUsers)?;
    let params = pagination.into_inner().validated();
    let items = container
        .supplier_users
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
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(list_supplier_users);
    cfg.service(find_supplier_user_by_user);
    cfg.service(find_supplier_user);
    cfg.service(create_supplier_user);
}
