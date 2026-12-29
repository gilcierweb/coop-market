use actix_web::{HttpResponse, get, post, web};
use uuid::Uuid;

use crate::authz::ability::{AbilityAction, AbilityResource, CurrentAbility};
use crate::errors::{AppError, AppResult};
use crate::models::order_item::{OrderItem, NewOrderItem};
use crate::repositories::container::AppContainer;

fn map_db_error(error: diesel::result::Error, entity: &str) -> AppError {
    match error {
        diesel::result::Error::NotFound => AppError::NotFound(entity.to_string()),
        other => AppError::Database(other),
    }
}


#[utoipa::path(get, path = "/api/v1/admin/orders/{order_id}/order-items", tag = "order_items", params(("order_id" = Uuid, Path, description = "Parent identifier")), responses((status = 200, description = "List of OrderItem", body = Vec<OrderItem>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/orders/{order_id}/order-items")]
pub async fn list_order_items_by_order(ability: CurrentAbility, container: web::Data<AppContainer>, order_id: web::Path<Uuid>) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::OrderItems)?;
    let items = container.order_items.list_by_order_id(&order_id.into_inner()).await.map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(items))
}


#[utoipa::path(post, path = "/api/v1/admin/order-items", tag = "order_items", request_body = NewOrderItem, responses((status = 201, description = "OrderItem created", body = OrderItem), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[post("/order-items")]
pub async fn create_order_item(ability: CurrentAbility, container: web::Data<AppContainer>, body: web::Json<NewOrderItem>) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Create, AbilityResource::OrderItems)?;
    let created = container.order_items.create(&body.into_inner()).await.map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}


pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(list_order_items_by_order);
    cfg.service(create_order_item);
}
