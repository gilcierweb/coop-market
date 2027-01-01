use actix_web::{HttpResponse, get, post, web};
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::authz::ability::{AbilityAction, AbilityResource, CurrentAbility};
use crate::errors::{AppError, AppResult};
use crate::models::surplus::{NewSurplus, Surplus};
use crate::repositories::container::AppContainer;
use crate::utils::pagination::{PaginatedResponse, PaginationParams};

fn map_db_error(error: diesel::result::Error, entity: &str) -> AppError {
    match error {
        diesel::result::Error::NotFound => AppError::NotFound(entity.to_string()),
        other => AppError::Database(other),
    }
}

#[utoipa::path(get, path = "/api/v1/admin/units/{unit_id}/surpluses", tag = "surpluses", params(("unit_id" = Uuid, Path, description = "Parent identifier")), responses((status = 200, description = "List of Surplus", body = Vec<Surplus>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/units/{unit_id}/surpluses")]
pub async fn list_surpluses_by_unit(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    unit_id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Surpluses)?;
    let items = container
        .surpluses
        .list_by_unit_id(&unit_id.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(items))
}

#[utoipa::path(get, path = "/api/v1/admin/surpluses/{id}", tag = "surpluses", params(("id" = Uuid, Path, description = "Resource identifier")), responses((status = 200, description = "Surplus found", body = Surplus), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority"), (status = 404, description = "Surplus not found")), security(("bearer_auth" = [])))]
#[get("/surpluses/{id}")]
pub async fn find_surplus(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Surpluses)?;
    let item = container
        .surpluses
        .find(&id.into_inner())
        .await
        .map_err(|e| map_db_error(e, "Surplus"))?;
    Ok(HttpResponse::Ok().json(item))
}

#[utoipa::path(post, path = "/api/v1/admin/surpluses", tag = "surpluses", request_body = NewSurplus, responses((status = 201, description = "Surplus created", body = Surplus), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[post("/surpluses")]
pub async fn create_surplus(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    body: web::Json<NewSurplus>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Create, AbilityResource::Surpluses)?;
    let created = container
        .surpluses
        .create(&body.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}

#[utoipa::path(get, path = "/api/v1/admin/surpluses", tag = "surpluses", params(("page" = Option<i64>, Query, description = "Page number (1-based)"), ("per_page" = Option<i64>, Query, description = "Items per page")), responses((status = 200, description = "Paginated list of Surplus", body = PaginatedResponse<Surplus>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/surpluses")]
pub async fn list_surpluses(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    pagination: web::Query<PaginationParams>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Surpluses)?;
    let params = pagination.into_inner().validated();
    let items = container
        .surpluses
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
#[derive(Debug, Deserialize, ToSchema)]
pub struct ApproveSurplusRequest {
    /// Reference of the assembly minutes that approved the surplus. Lei 5.764
    /// ties the distribution to registered minutes, so it cannot be blank.
    pub assembly_minutes_reference: String,
}

#[utoipa::path(post, path = "/api/v1/admin/surpluses/{id}/approve", tag = "surpluses", params(("id" = Uuid, Path, description = "Resource identifier")), request_body = ApproveSurplusRequest, responses((status = 200, description = "Surplus approved by the assembly", body = Surplus), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority"), (status = 422, description = "Surplus is not calculated or the minutes reference is blank")), security(("bearer_auth" = [])))]
#[post("/surpluses/{id}/approve")]
pub async fn approve_surplus(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    id: web::Path<Uuid>,
    body: web::Json<ApproveSurplusRequest>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Update, AbilityResource::Surpluses)?;
    let surplus = container
        .surplus_service
        .approve_by_assembly(
            id.into_inner(),
            ability.subject(),
            &body.assembly_minutes_reference,
        )
        .await?;
    Ok(HttpResponse::Ok().json(surplus))
}

#[utoipa::path(post, path = "/api/v1/admin/surpluses/{id}/distribute", tag = "surpluses", params(("id" = Uuid, Path, description = "Resource identifier")), responses((status = 200, description = "Surplus distributed to member credit", body = Surplus), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority"), (status = 422, description = "Surplus is not approved by the assembly")), security(("bearer_auth" = [])))]
#[post("/surpluses/{id}/distribute")]
pub async fn distribute_surplus(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Update, AbilityResource::Surpluses)?;
    let surplus = container
        .surplus_service
        .distribute(id.into_inner(), ability.subject())
        .await?;
    Ok(HttpResponse::Ok().json(surplus))
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(list_surpluses);
    cfg.service(list_surpluses_by_unit);
    cfg.service(find_surplus);
    cfg.service(create_surplus);
    cfg.service(approve_surplus);
    cfg.service(distribute_surplus);
}
