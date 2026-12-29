use actix_web::{HttpResponse, get, post, web};
use uuid::Uuid;

use crate::authz::ability::{AbilityAction, AbilityResource, CurrentAbility};
use crate::errors::{AppError, AppResult};
use crate::models::stock_movement::{StockMovement, NewStockMovement};
use crate::repositories::container::AppContainer;

fn map_db_error(error: diesel::result::Error, entity: &str) -> AppError {
    match error {
        diesel::result::Error::NotFound => AppError::NotFound(entity.to_string()),
        other => AppError::Database(other),
    }
}


#[utoipa::path(get, path = "/api/v1/admin/products/{product_id}/stock-movements", tag = "stock_movements", params(("product_id" = Uuid, Path, description = "Parent identifier")), responses((status = 200, description = "List of StockMovement", body = Vec<StockMovement>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/products/{product_id}/stock-movements")]
pub async fn list_stock_movements_by_product(ability: CurrentAbility, container: web::Data<AppContainer>, product_id: web::Path<Uuid>) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::StockMovements)?;
    let items = container.stock_movements.list_by_product_id(&product_id.into_inner()).await.map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(items))
}


#[utoipa::path(post, path = "/api/v1/admin/stock-movements", tag = "stock_movements", request_body = NewStockMovement, responses((status = 201, description = "StockMovement created", body = StockMovement), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[post("/stock-movements")]
pub async fn create_stock_movement(ability: CurrentAbility, container: web::Data<AppContainer>, body: web::Json<NewStockMovement>) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Create, AbilityResource::StockMovements)?;
    let created = container.stock_movements.create(&body.into_inner()).await.map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}


pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(list_stock_movements_by_product);
    cfg.service(create_stock_movement);
}
