//! Member-facing order endpoints of the portal.
//!
//! Every handler resolves the authenticated user to its cooperative member
//! and only ever reads or mutates that member's orders. The order placement
//! rules (price snapshot, total, stock and credit) live in `OrderService`;
//! this layer only maps HTTP and enforces ownership.

use actix_web::{HttpResponse, get, post, web};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::models::order::{Order, OrderPaymentMethod};
use crate::repositories::container::AppContainer;
use crate::services::order_service::{OrderItemDetail, PlaceOrderItem, PortalPixPayment};

use super::portal_common::require_member;

#[derive(Debug, Deserialize, ToSchema)]
pub struct PlaceOrderItemRequest {
    pub product_id: Uuid,
    pub quantity: i32,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PlaceOrderRequest {
    /// Canonical payment method discriminant: `upfront`, `mutual_credit` or
    /// `pix`.
    pub payment_method: String,
    pub items: Vec<PlaceOrderItemRequest>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct OrderDetailResponse {
    pub order: Order,
    pub items: Vec<OrderItemDetail>,
    /// Present only for Pix orders; carries the payable BR Code while pending.
    pub pix: Option<PortalPixPayment>,
}

#[utoipa::path(
    post,
    path = "/api/v1/portal/orders",
    tag = "portal_orders",
    request_body = PlaceOrderRequest,
    responses((status = 201, description = "Order placed", body = crate::services::order_service::OrderPlacement)),
    security(("bearer_auth" = []))
)]
#[post("/orders")]
pub async fn create_order(
    user: AuthUser,
    container: web::Data<AppContainer>,
    body: web::Json<PlaceOrderRequest>,
) -> AppResult<HttpResponse> {
    let user_id = user.claims().sub;
    let member = require_member(&container, user_id).await?;

    let payment_method = OrderPaymentMethod::parse(body.payment_method.trim())
        .ok_or_else(|| AppError::Validation("invalid payment_method".to_string()))?;

    let items = body
        .items
        .iter()
        .map(|item| PlaceOrderItem {
            product_id: item.product_id,
            quantity: item.quantity,
        })
        .collect();

    let placement = container
        .order_service
        .place_order(member.id, payment_method, items, user_id)
        .await?;

    Ok(HttpResponse::Created().json(placement))
}

#[utoipa::path(
    get,
    path = "/api/v1/portal/orders",
    tag = "portal_orders",
    responses((status = 200, description = "Orders of the caller", body = Vec<Order>)),
    security(("bearer_auth" = []))
)]
#[get("/orders")]
pub async fn list_orders(
    user: AuthUser,
    container: web::Data<AppContainer>,
) -> AppResult<HttpResponse> {
    let member = require_member(&container, user.claims().sub).await?;
    let orders = container
        .orders
        .list_by_member_id(&member.id)
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(orders))
}

#[utoipa::path(
    get,
    path = "/api/v1/portal/orders/{id}",
    tag = "portal_orders",
    params(("id" = Uuid, Path, description = "Order identifier")),
    responses((status = 200, description = "Order with items", body = OrderDetailResponse)),
    security(("bearer_auth" = []))
)]
#[get("/orders/{id}")]
pub async fn find_order(
    user: AuthUser,
    container: web::Data<AppContainer>,
    order_id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    let member = require_member(&container, user.claims().sub).await?;
    let order_id = order_id.into_inner();

    let order = container
        .orders
        .find(&order_id)
        .await
        .map_err(|error| AppError::from_diesel(error, "Order"))?;

    if order.member_id != member.id {
        // Do not reveal that another member's order exists.
        return Err(AppError::NotFound("Order".to_string()));
    }

    let items = container.order_service.list_item_details(order.id).await?;
    let pix = container.order_service.portal_pix_details(&order).await?;

    Ok(HttpResponse::Ok().json(OrderDetailResponse { order, items, pix }))
}

#[utoipa::path(
    post,
    path = "/api/v1/portal/orders/{id}/cancel",
    tag = "portal_orders",
    params(("id" = Uuid, Path, description = "Order identifier")),
    responses((status = 200, description = "Cancelled order", body = Order)),
    security(("bearer_auth" = []))
)]
#[post("/orders/{id}/cancel")]
pub async fn cancel_order(
    user: AuthUser,
    container: web::Data<AppContainer>,
    order_id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    let user_id = user.claims().sub;
    let member = require_member(&container, user_id).await?;
    let order_id = order_id.into_inner();

    let order = container
        .orders
        .find(&order_id)
        .await
        .map_err(|error| AppError::from_diesel(error, "Order"))?;
    if order.member_id != member.id {
        return Err(AppError::NotFound("Order".to_string()));
    }

    let cancelled = container
        .order_service
        .cancel_order(order_id, user_id)
        .await?;
    Ok(HttpResponse::Ok().json(cancelled))
}

#[utoipa::path(
    get,
    path = "/api/v1/portal/orders/analytics",
    tag = "portal_orders",
    responses((status = 200, description = "Orders analytics of the caller", body = crate::services::dashboard_analytics_service::PortalOrdersAnalytics), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")),
    security(("bearer_auth" = []))
)]
#[get("/orders/analytics")]
pub async fn analytics_orders(
    user: AuthUser,
    container: web::Data<AppContainer>,
) -> AppResult<HttpResponse> {
    let member = require_member(&container, user.claims().sub).await?;
    // Six months covers the portal chart window without a query surface.
    const WINDOW_MONTHS: i64 = 6;
    let analytics = container
        .dashboard_analytics
        .portal_orders_analytics(member.id, WINDOW_MONTHS)
        .await?;
    Ok(HttpResponse::Ok().json(analytics))
}

pub fn config(cfg: &mut web::ServiceConfig) {
    // The static analytics route registers before the dynamic /orders/{id}
    // one, or actix sends /orders/analytics to the UUID path parser.
    cfg.service(analytics_orders);
    cfg.service(create_order);
    cfg.service(list_orders);
    cfg.service(find_order);
    cfg.service(cancel_order);
}
