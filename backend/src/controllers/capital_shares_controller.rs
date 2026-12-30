use actix_web::{HttpResponse, get, post, web};
use uuid::Uuid;

use crate::authz::ability::{AbilityAction, AbilityResource, CurrentAbility};
use crate::errors::{AppError, AppResult};
use crate::models::capital_share::{CapitalShare, NewCapitalShare};
use crate::repositories::container::AppContainer;
use crate::utils::pagination::{PaginatedResponse, PaginationParams};

fn map_db_error(error: diesel::result::Error, entity: &str) -> AppError {
    match error {
        diesel::result::Error::NotFound => AppError::NotFound(entity.to_string()),
        other => AppError::Database(other),
    }
}

#[utoipa::path(get, path = "/api/v1/admin/members/{member_id}/capital-shares", tag = "capital_shares", params(("member_id" = Uuid, Path, description = "Parent identifier")), responses((status = 200, description = "List of CapitalShare", body = Vec<CapitalShare>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/members/{member_id}/capital-shares")]
pub async fn list_capital_shares_by_member(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    member_id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::CapitalShares)?;
    let items = container
        .capital_shares
        .list_by_member_id(&member_id.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(items))
}

#[utoipa::path(get, path = "/api/v1/admin/capital-shares/{id}", tag = "capital_shares", params(("id" = Uuid, Path, description = "Resource identifier")), responses((status = 200, description = "CapitalShare found", body = CapitalShare), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority"), (status = 404, description = "CapitalShare not found")), security(("bearer_auth" = [])))]
#[get("/capital-shares/{id}")]
pub async fn find_capital_share(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::CapitalShares)?;
    let item = container
        .capital_shares
        .find(&id.into_inner())
        .await
        .map_err(|e| map_db_error(e, "CapitalShare"))?;
    Ok(HttpResponse::Ok().json(item))
}

#[utoipa::path(post, path = "/api/v1/admin/capital-shares", tag = "capital_shares", request_body = NewCapitalShare, responses((status = 201, description = "CapitalShare created", body = CapitalShare), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[post("/capital-shares")]
pub async fn create_capital_share(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    body: web::Json<NewCapitalShare>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Create, AbilityResource::CapitalShares)?;
    let created = container
        .capital_shares
        .create(&body.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}

#[utoipa::path(get, path = "/api/v1/admin/capital-shares", tag = "capital_shares", params(("page" = Option<i64>, Query, description = "Page number (1-based)"), ("per_page" = Option<i64>, Query, description = "Items per page")), responses((status = 200, description = "Paginated list of CapitalShare", body = PaginatedResponse<CapitalShare>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/capital-shares")]
pub async fn list_capital_shares(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    pagination: web::Query<PaginationParams>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::CapitalShares)?;
    let params = pagination.into_inner().validated();
    let items = container
        .capital_shares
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
    cfg.service(list_capital_shares);
    cfg.service(list_capital_shares_by_member);
    cfg.service(find_capital_share);
    cfg.service(create_capital_share);
}
