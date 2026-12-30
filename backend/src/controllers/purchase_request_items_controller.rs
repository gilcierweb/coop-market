use actix_web::{HttpResponse, get, post, web};
use uuid::Uuid;

use crate::authz::ability::{AbilityAction, AbilityResource, CurrentAbility};
use crate::errors::{AppError, AppResult};
use crate::models::purchase_request_item::{NewPurchaseRequestItem, PurchaseRequestItem};
use crate::repositories::container::AppContainer;
use crate::utils::pagination::{PaginatedResponse, PaginationParams};

#[utoipa::path(get, path = "/api/v1/admin/purchase-requests/{purchase_request_id}/purchase-request-items", tag = "purchase_request_items", params(("purchase_request_id" = Uuid, Path, description = "Parent identifier")), responses((status = 200, description = "List of PurchaseRequestItem", body = Vec<PurchaseRequestItem>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/purchase-requests/{purchase_request_id}/purchase-request-items")]
pub async fn list_purchase_request_items_by_purchase_request(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    purchase_request_id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::PurchaseRequestItems)?;
    let items = container
        .purchase_request_items
        .list_by_purchase_request_id(&purchase_request_id.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(items))
}

#[utoipa::path(post, path = "/api/v1/admin/purchase-request-items", tag = "purchase_request_items", request_body = NewPurchaseRequestItem, responses((status = 201, description = "PurchaseRequestItem created", body = PurchaseRequestItem), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[post("/purchase-request-items")]
pub async fn create_purchase_request_item(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    body: web::Json<NewPurchaseRequestItem>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Create, AbilityResource::PurchaseRequestItems)?;
    let created = container
        .purchase_request_items
        .create(&body.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}

#[utoipa::path(get, path = "/api/v1/admin/purchase-request-items", tag = "purchase_request_items", params(("page" = Option<i64>, Query, description = "Page number (1-based)"), ("per_page" = Option<i64>, Query, description = "Items per page")), responses((status = 200, description = "Paginated list of PurchaseRequestItem", body = PaginatedResponse<PurchaseRequestItem>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/purchase-request-items")]
pub async fn list_purchase_request_items(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    pagination: web::Query<PaginationParams>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::PurchaseRequestItems)?;
    let params = pagination.into_inner().validated();
    let items = container
        .purchase_request_items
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
    cfg.service(list_purchase_request_items);
    cfg.service(list_purchase_request_items_by_purchase_request);
    cfg.service(create_purchase_request_item);
}
