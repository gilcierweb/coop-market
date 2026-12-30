use actix_web::{HttpResponse, get, post, web};
use uuid::Uuid;

use crate::authz::ability::{AbilityAction, AbilityResource, CurrentAbility};
use crate::errors::{AppError, AppResult};
use crate::models::order::{NewOrder, Order};
use crate::repositories::container::AppContainer;
use crate::utils::pagination::{PaginatedResponse, PaginationParams};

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
    body: web::Json<NewOrder>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Create, AbilityResource::Orders)?;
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
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(list_orders);
    cfg.service(list_orders_by_member);
    cfg.service(find_order);
    cfg.service(create_order);
}
