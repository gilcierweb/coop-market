use actix_web::{HttpResponse, get, post, web};
use uuid::Uuid;

use crate::authz::ability::{AbilityAction, AbilityResource, CurrentAbility};
use crate::errors::{AppError, AppResult};
use crate::models::order_item::{NewOrderItem, OrderItem};
use crate::repositories::container::AppContainer;
use crate::utils::pagination::{PaginatedResponse, PaginationParams};

#[utoipa::path(get, path = "/api/v1/admin/orders/{order_id}/order-items", tag = "order_items", params(("order_id" = Uuid, Path, description = "Parent identifier")), responses((status = 200, description = "List of OrderItem", body = Vec<OrderItem>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/orders/{order_id}/order-items")]
pub async fn list_order_items_by_order(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    order_id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::OrderItems)?;
    let items = container
        .order_items
        .list_by_order_id(&order_id.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(items))
}

#[utoipa::path(post, path = "/api/v1/admin/order-items", tag = "order_items", request_body = NewOrderItem, responses((status = 201, description = "OrderItem created", body = OrderItem), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[post("/order-items")]
pub async fn create_order_item(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    body: web::Json<NewOrderItem>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Create, AbilityResource::OrderItems)?;
    let created = container
        .order_items
        .create(&body.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}

#[utoipa::path(get, path = "/api/v1/admin/order-items", tag = "order_items", params(("page" = Option<i64>, Query, description = "Page number (1-based)"), ("per_page" = Option<i64>, Query, description = "Items per page")), responses((status = 200, description = "Paginated list of OrderItem", body = PaginatedResponse<OrderItem>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/order-items")]
pub async fn list_order_items(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    pagination: web::Query<PaginationParams>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::OrderItems)?;
    let params = pagination.into_inner().validated();
    let items = container
        .order_items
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
    cfg.service(list_order_items);
    cfg.service(list_order_items_by_order);
    cfg.service(create_order_item);
}
