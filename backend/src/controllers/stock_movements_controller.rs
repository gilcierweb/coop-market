use actix_web::{HttpResponse, get, post, web};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::authz::ability::{AbilityAction, AbilityResource, CurrentAbility};
use crate::errors::AppResult;
use crate::middleware::auth::AuthUser;
use crate::models::stock_movement::{StockMovement, StockMovementType};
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
        .map_err(crate::errors::AppError::Database)?;
    Ok(HttpResponse::Ok().json(items))
}

/// Body an administrator submits to record a stock movement by hand. The
/// creator comes from the session, and the order references stay with the
/// order lifecycle: a manual movement never carries them.
#[derive(Deserialize, ToSchema)]
pub struct NewManualStockMovement {
    pub product_id: Uuid,
    pub movement_type: StockMovementType,
    pub quantity: i32,
    pub reference_note: Option<String>,
}

/// The movement plus the resulting balance, so the form can show the new
/// stock and the low-stock signal right after the save.
#[derive(Serialize, ToSchema)]
pub struct StockMovementResponse {
    pub movement: StockMovement,
    pub stock_quantity: i32,
    pub below_minimum: bool,
}

#[utoipa::path(post, path = "/api/v1/admin/stock-movements", tag = "stock_movements", request_body = NewManualStockMovement, responses((status = 201, description = "Stock movement recorded", body = StockMovementResponse), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority"), (status = 404, description = "Product not found"), (status = 422, description = "Validation error")), security(("bearer_auth" = [])))]
#[post("/stock-movements")]
pub async fn create_stock_movement(
    user: AuthUser,
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    body: web::Json<NewManualStockMovement>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Create, AbilityResource::StockMovements)?;
    let request = body.into_inner();
    let result = container
        .inventory
        .record_manual(
            request.product_id,
            request.movement_type,
            request.quantity,
            user.claims().sub,
            request.reference_note,
        )
        .await?;
    Ok(HttpResponse::Created().json(StockMovementResponse {
        movement: result.movement,
        stock_quantity: result.product.stock_quantity,
        below_minimum: result.below_minimum,
    }))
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
        .map_err(crate::errors::AppError::Database)?;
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
