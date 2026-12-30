use actix_web::{HttpResponse, get, post, web};
use uuid::Uuid;

use crate::authz::ability::{AbilityAction, AbilityResource, CurrentAbility};
use crate::errors::{AppError, AppResult};
use crate::models::stock_movement::{NewStockMovement, StockMovement};
use crate::repositories::container::AppContainer;
use crate::utils::pagination::{PaginatedResponse, PaginationParams};

#[utoipa::path(get, path = "/api/v1/admin/products/{product_id}/stock-movements", tag = "stock_movements", params(("product_id" = Uuid, Path, description = "Parent identifier")), responses((status = 200, description = "List of StockMovement", body = Vec<StockMovement>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/products/{product_id}/stock-movements")]
pub async fn list_stock_movements_by_product(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    product_id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::StockMovements)?;
    let items = container
        .stock_movements
        .list_by_product_id(&product_id.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(items))
}

#[utoipa::path(post, path = "/api/v1/admin/stock-movements", tag = "stock_movements", request_body = NewStockMovement, responses((status = 201, description = "StockMovement created", body = StockMovement), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[post("/stock-movements")]
pub async fn create_stock_movement(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    body: web::Json<NewStockMovement>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Create, AbilityResource::StockMovements)?;
    let created = container
        .stock_movements
        .create(&body.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}

#[utoipa::path(get, path = "/api/v1/admin/stock-movements", tag = "stock_movements", params(("page" = Option<i64>, Query, description = "Page number (1-based)"), ("per_page" = Option<i64>, Query, description = "Items per page")), responses((status = 200, description = "Paginated list of StockMovement", body = PaginatedResponse<StockMovement>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/stock-movements")]
pub async fn list_stock_movements(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    pagination: web::Query<PaginationParams>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::StockMovements)?;
    let params = pagination.into_inner().validated();
    let items = container
        .stock_movements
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
    cfg.service(list_stock_movements);
    cfg.service(list_stock_movements_by_product);
    cfg.service(create_stock_movement);
}
