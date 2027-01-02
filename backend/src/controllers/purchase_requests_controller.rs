use actix_web::{HttpResponse, get, post, web};
use uuid::Uuid;

use crate::authz::ability::{AbilityAction, AbilityResource, CurrentAbility};
use crate::errors::{AppError, AppResult};
use crate::models::purchase_request::{NewPurchaseRequest, PurchaseRequest};
use crate::repositories::container::AppContainer;
use crate::utils::pagination::{PaginatedResponse, PaginationParams};

fn map_db_error(error: diesel::result::Error, entity: &str) -> AppError {
    match error {
        diesel::result::Error::NotFound => AppError::NotFound(entity.to_string()),
        other => AppError::Database(other),
    }
}

#[utoipa::path(get, path = "/api/v1/admin/purchase-requests", tag = "purchase_requests", params(("page" = Option<i64>, Query, description = "Page number (1-based)"), ("per_page" = Option<i64>, Query, description = "Items per page")), responses((status = 200, description = "Paginated list of PurchaseRequest", body = PaginatedResponse<PurchaseRequest>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/purchase-requests")]
pub async fn list_purchase_requests(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    pagination: web::Query<PaginationParams>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::PurchaseRequests)?;
    let params = pagination.into_inner().validated();
    let items = container
        .purchase_requests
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

#[utoipa::path(
    get,
    path = "/api/v1/admin/purchase-requests/{id}/detail",
    tag = "purchase_requests",
    params(("id" = Uuid, Path, description = "Purchase request identifier")),
    responses(
        (status = 200, description = "Purchase request aggregate detail", body = crate::services::purchase_request_service::PurchaseRequestDetailResponse),
        (status = 401, description = "Authentication required"),
        (status = 403, description = "Missing authority"),
        (status = 404, description = "PurchaseRequest not found")
    ),
    security(("bearer_auth" = []))
)]
#[get("/purchase-requests/{id}/detail")]
pub async fn detail_purchase_request(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::PurchaseRequests)?;
    let detail = container
        .purchase_request_service
        .detail(id.into_inner())
        .await?;
    Ok(HttpResponse::Ok().json(detail))
}

#[utoipa::path(get, path = "/api/v1/admin/purchase-requests/{id}", tag = "purchase_requests", params(("id" = Uuid, Path, description = "Resource identifier")), responses((status = 200, description = "PurchaseRequest found", body = PurchaseRequest), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority"), (status = 404, description = "PurchaseRequest not found")), security(("bearer_auth" = [])))]
#[get("/purchase-requests/{id}")]
pub async fn find_purchase_request(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::PurchaseRequests)?;
    let item = container
        .purchase_requests
        .find(&id.into_inner())
        .await
        .map_err(|e| map_db_error(e, "PurchaseRequest"))?;
    Ok(HttpResponse::Ok().json(item))
}

#[utoipa::path(post, path = "/api/v1/admin/purchase-requests", tag = "purchase_requests", request_body = NewPurchaseRequest, responses((status = 201, description = "PurchaseRequest created", body = PurchaseRequest), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[post("/purchase-requests")]
pub async fn create_purchase_request(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    body: web::Json<NewPurchaseRequest>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Create, AbilityResource::PurchaseRequests)?;
    let created = container
        .purchase_requests
        .create(&body.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(list_purchase_requests);
    cfg.service(detail_purchase_request);
    cfg.service(find_purchase_request);
    cfg.service(create_purchase_request);
}
