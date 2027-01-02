use actix_web::{HttpResponse, get, post, web};
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::authz::ability::{AbilityAction, AbilityResource, CurrentAbility};
use crate::errors::{AppError, AppResult};
use crate::models::order::{NewOrder, Order};
use crate::repositories::container::AppContainer;
use crate::services::dashboard_analytics_service::OrdersAnalytics;
use crate::utils::pagination::{PaginatedResponse, PaginationParams};

#[derive(Debug, Deserialize, ToSchema)]
pub struct PickupByCodeRequest {
    /// Member-facing pickup code (case-insensitive; surrounding spaces ignored).
    pub code: String,
}

fn map_db_error(error: diesel::result::Error, entity: &str) -> AppError {
    match error {
        diesel::result::Error::NotFound => AppError::NotFound(entity.to_string()),
        other => AppError::Database(other),
    }
}

#[utoipa::path(get, path = "/api/v1/admin/members/{member_id}/orders", tag = "orders", params(("member_id" = Uuid, Path, description = "Parent identifier")), responses((status = 200, description = "List of Order", body = Vec<Order>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/members/{member_id}/orders")]
pub async fn list_orders_by_member(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    member_id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Orders)?;
    let items = container
        .orders
        .list_by_member_id(&member_id.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(items))
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/orders/{id}/detail",
    tag = "orders",
    params(("id" = Uuid, Path, description = "Order identifier")),
    responses(
        (status = 200, description = "Order aggregate detail", body = crate::services::order_service::OrderDetailResponse),
        (status = 401, description = "Authentication required"),
        (status = 403, description = "Missing authority"),
        (status = 404, description = "Order not found")
    ),
    security(("bearer_auth" = []))
)]
#[get("/orders/{id}/detail")]
pub async fn detail_order(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Orders)?;
    let detail = container.order_service.detail(id.into_inner()).await?;
    Ok(HttpResponse::Ok().json(detail))
}

#[utoipa::path(get, path = "/api/v1/admin/orders/{id}", tag = "orders", params(("id" = Uuid, Path, description = "Resource identifier")), responses((status = 200, description = "Order found", body = Order), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority"), (status = 404, description = "Order not found")), security(("bearer_auth" = [])))]
#[get("/orders/{id}")]
pub async fn find_order(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Orders)?;
    let item = container
        .orders
        .find(&id.into_inner())
        .await
        .map_err(|e| map_db_error(e, "Order"))?;
    Ok(HttpResponse::Ok().json(item))
}

#[utoipa::path(post, path = "/api/v1/admin/orders", tag = "orders", request_body = NewOrder, responses((status = 201, description = "Order created", body = Order), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[post("/orders")]
pub async fn create_order(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    mut body: web::Json<NewOrder>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Create, AbilityResource::Orders)?;
    // The pickup code is server-owned: the admin CRUD path generates one so
    // the unique NOT NULL column never depends on the request body.
    body.pickup_code = crate::services::order_service::generate_pickup_code();
    let created = container
        .orders
        .create(&body.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}

#[utoipa::path(get, path = "/api/v1/admin/orders", tag = "orders", params(("page" = Option<i64>, Query, description = "Page number (1-based)"), ("per_page" = Option<i64>, Query, description = "Items per page")), responses((status = 200, description = "Paginated list of Order", body = PaginatedResponse<Order>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/orders")]
pub async fn list_orders(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    pagination: web::Query<PaginationParams>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Orders)?;
    let params = pagination.into_inner().validated();
    let items = container.orders.all().await.map_err(AppError::Database)?;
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
    post,
    path = "/api/v1/admin/orders/pickup-by-code",
    tag = "orders",
    request_body = PickupByCodeRequest,
    responses(
        (status = 200, description = "Order marked as picked up", body = Order),
        (status = 400, description = "Empty or invalid pickup code"),
        (status = 401, description = "Authentication required"),
        (status = 403, description = "Missing authority"),
        (status = 404, description = "No order with that code"),
        (status = 422, description = "Order state does not allow pickup")
    ),
    security(("bearer_auth" = []))
)]
#[post("/orders/pickup-by-code")]
pub async fn pickup_order_by_code(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    body: web::Json<PickupByCodeRequest>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Update, AbilityResource::Orders)?;
    let order = container.order_service.pickup_by_code(&body.code).await?;
    Ok(HttpResponse::Ok().json(order))
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/orders/{id}/confirm-payment",
    tag = "orders",
    params(("id" = Uuid, Path, description = "Order identifier")),
    responses(
        (status = 200, description = "Pix payment confirmed and order advanced", body = Order),
        (status = 401, description = "Authentication required"),
        (status = 403, description = "Missing authority"),
        (status = 404, description = "Order or Pix payment not found"),
        (status = 422, description = "Order state does not allow confirmation")
    ),
    security(("bearer_auth" = []))
)]
#[post("/orders/{id}/confirm-payment")]
pub async fn confirm_order_payment(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    order_id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Update, AbilityResource::Orders)?;
    let order = container
        .order_service
        .confirm_pix_payment(order_id.into_inner())
        .await?;
    Ok(HttpResponse::Ok().json(order))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct OrdersAnalyticsQuery {
    /// Window length in UTC days, 1 to 365 (default 30).
    pub window_days: Option<i64>,
}

#[utoipa::path(get, path = "/api/v1/admin/orders/analytics", tag = "orders", params(("window_days" = Option<i64>, Query, description = "Window length in UTC days, 1 to 365, default 30")), responses((status = 200, description = "Orders analytics for the window", body = OrdersAnalytics), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/orders/analytics")]
pub async fn analytics_orders(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    query: web::Query<OrdersAnalyticsQuery>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Orders)?;
    let window_days = query.window_days.unwrap_or(30).clamp(1, 365);
    let analytics = container
        .dashboard_analytics
        .admin_orders_analytics(window_days)
        .await?;
    Ok(HttpResponse::Ok().json(analytics))
}

pub fn config(cfg: &mut web::ServiceConfig) {
    // The static analytics route registers before the dynamic /orders/{id}
    // one, or actix sends /orders/analytics to the UUID path parser.
    cfg.service(analytics_orders);
    cfg.service(list_orders);
    cfg.service(list_orders_by_member);
    cfg.service(detail_order);
    cfg.service(find_order);
    cfg.service(create_order);
    cfg.service(pickup_order_by_code);
    cfg.service(confirm_order_payment);
}
