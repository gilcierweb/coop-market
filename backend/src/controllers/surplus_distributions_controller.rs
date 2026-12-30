use actix_web::{HttpResponse, get, post, web};
use uuid::Uuid;

use crate::authz::ability::{AbilityAction, AbilityResource, CurrentAbility};
use crate::errors::{AppError, AppResult};
use crate::models::surplus_distribution::{NewSurplusDistribution, SurplusDistribution};
use crate::repositories::container::AppContainer;
use crate::utils::pagination::{PaginatedResponse, PaginationParams};

#[utoipa::path(get, path = "/api/v1/admin/surpluses/{surplus_id}/surplus-distributions", tag = "surplus_distributions", params(("surplus_id" = Uuid, Path, description = "Parent identifier")), responses((status = 200, description = "List of SurplusDistribution", body = Vec<SurplusDistribution>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/surpluses/{surplus_id}/surplus-distributions")]
pub async fn list_surplus_distributions_by_surplus(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    surplus_id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::SurplusDistributions)?;
    let items = container
        .surplus_distributions
        .list_by_surplus_id(&surplus_id.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(items))
}

#[utoipa::path(get, path = "/api/v1/admin/members/{member_id}/surplus-distributions", tag = "surplus_distributions", params(("member_id" = Uuid, Path, description = "Parent identifier")), responses((status = 200, description = "List of SurplusDistribution", body = Vec<SurplusDistribution>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/members/{member_id}/surplus-distributions")]
pub async fn list_surplus_distributions_by_member(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    member_id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::SurplusDistributions)?;
    let items = container
        .surplus_distributions
        .list_by_member_id(&member_id.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(items))
}

#[utoipa::path(post, path = "/api/v1/admin/surplus-distributions", tag = "surplus_distributions", request_body = NewSurplusDistribution, responses((status = 201, description = "SurplusDistribution created", body = SurplusDistribution), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[post("/surplus-distributions")]
pub async fn create_surplus_distribution(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    body: web::Json<NewSurplusDistribution>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Create, AbilityResource::SurplusDistributions)?;
    let created = container
        .surplus_distributions
        .create(&body.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}

#[utoipa::path(get, path = "/api/v1/admin/surplus-distributions", tag = "surplus_distributions", params(("page" = Option<i64>, Query, description = "Page number (1-based)"), ("per_page" = Option<i64>, Query, description = "Items per page")), responses((status = 200, description = "Paginated list of SurplusDistribution", body = PaginatedResponse<SurplusDistribution>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/surplus-distributions")]
pub async fn list_surplus_distributions(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    pagination: web::Query<PaginationParams>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::SurplusDistributions)?;
    let params = pagination.into_inner().validated();
    let items = container
        .surplus_distributions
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
    cfg.service(list_surplus_distributions);
    cfg.service(list_surplus_distributions_by_surplus);
    cfg.service(list_surplus_distributions_by_member);
    cfg.service(create_surplus_distribution);
}
