use actix_web::{HttpResponse, get, post, web};
use uuid::Uuid;

use crate::authz::ability::{AbilityAction, AbilityResource, CurrentAbility};
use crate::errors::{AppError, AppResult};
use crate::models::financial_entry::{FinancialEntry, NewFinancialEntry};
use crate::repositories::container::AppContainer;
use crate::utils::pagination::{PaginatedResponse, PaginationParams};

fn map_db_error(error: diesel::result::Error, entity: &str) -> AppError {
    match error {
        diesel::result::Error::NotFound => AppError::NotFound(entity.to_string()),
        other => AppError::Database(other),
    }
}

#[utoipa::path(get, path = "/api/v1/admin/members/{member_id}/financial-entries", tag = "financial_entries", params(("member_id" = Uuid, Path, description = "Parent identifier")), responses((status = 200, description = "List of FinancialEntry", body = Vec<FinancialEntry>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/members/{member_id}/financial-entries")]
pub async fn list_financial_entries_by_member(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    member_id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::FinancialEntries)?;
    let items = container
        .financial_entries
        .list_by_member_id(&member_id.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(items))
}

#[utoipa::path(get, path = "/api/v1/admin/financial-entries/{id}", tag = "financial_entries", params(("id" = Uuid, Path, description = "Resource identifier")), responses((status = 200, description = "FinancialEntry found", body = FinancialEntry), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority"), (status = 404, description = "FinancialEntry not found")), security(("bearer_auth" = [])))]
#[get("/financial-entries/{id}")]
pub async fn find_financial_entry(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::FinancialEntries)?;
    let item = container
        .financial_entries
        .find(&id.into_inner())
        .await
        .map_err(|e| map_db_error(e, "FinancialEntry"))?;
    Ok(HttpResponse::Ok().json(item))
}

#[utoipa::path(post, path = "/api/v1/admin/financial-entries", tag = "financial_entries", request_body = NewFinancialEntry, responses((status = 201, description = "FinancialEntry created", body = FinancialEntry), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[post("/financial-entries")]
pub async fn create_financial_entry(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    body: web::Json<NewFinancialEntry>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Create, AbilityResource::FinancialEntries)?;
    let created = container
        .financial_entries
        .create(&body.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}

#[utoipa::path(get, path = "/api/v1/admin/financial-entries", tag = "financial_entries", params(("page" = Option<i64>, Query, description = "Page number (1-based)"), ("per_page" = Option<i64>, Query, description = "Items per page")), responses((status = 200, description = "Paginated list of FinancialEntry", body = PaginatedResponse<FinancialEntry>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/financial-entries")]
pub async fn list_financial_entries(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    pagination: web::Query<PaginationParams>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::FinancialEntries)?;
    let params = pagination.into_inner().validated();
    let items = container
        .financial_entries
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
    cfg.service(list_financial_entries);
    cfg.service(list_financial_entries_by_member);
    cfg.service(find_financial_entry);
    cfg.service(create_financial_entry);
}
