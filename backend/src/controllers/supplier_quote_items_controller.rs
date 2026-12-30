use actix_web::{HttpResponse, get, post, web};
use uuid::Uuid;

use crate::authz::ability::{AbilityAction, AbilityResource, CurrentAbility};
use crate::errors::{AppError, AppResult};
use crate::models::supplier_quote_item::{NewSupplierQuoteItem, SupplierQuoteItem};
use crate::repositories::container::AppContainer;
use crate::utils::pagination::{PaginatedResponse, PaginationParams};

#[utoipa::path(get, path = "/api/v1/admin/supplier-quotes/{supplier_quote_id}/supplier-quote-items", tag = "supplier_quote_items", params(("supplier_quote_id" = Uuid, Path, description = "Parent identifier")), responses((status = 200, description = "List of SupplierQuoteItem", body = Vec<SupplierQuoteItem>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/supplier-quotes/{supplier_quote_id}/supplier-quote-items")]
pub async fn list_supplier_quote_items_by_supplier_quote(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    supplier_quote_id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::SupplierQuoteItems)?;
    let items = container
        .supplier_quote_items
        .list_by_quote_id(&supplier_quote_id.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(items))
}

#[utoipa::path(post, path = "/api/v1/admin/supplier-quote-items", tag = "supplier_quote_items", request_body = NewSupplierQuoteItem, responses((status = 201, description = "SupplierQuoteItem created", body = SupplierQuoteItem), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[post("/supplier-quote-items")]
pub async fn create_supplier_quote_item(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    body: web::Json<NewSupplierQuoteItem>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Create, AbilityResource::SupplierQuoteItems)?;
    let created = container
        .supplier_quote_items
        .create(&body.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}

#[utoipa::path(get, path = "/api/v1/admin/supplier-quote-items", tag = "supplier_quote_items", params(("page" = Option<i64>, Query, description = "Page number (1-based)"), ("per_page" = Option<i64>, Query, description = "Items per page")), responses((status = 200, description = "Paginated list of SupplierQuoteItem", body = PaginatedResponse<SupplierQuoteItem>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/supplier-quote-items")]
pub async fn list_supplier_quote_items(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    pagination: web::Query<PaginationParams>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::SupplierQuoteItems)?;
    let params = pagination.into_inner().validated();
    let items = container
        .supplier_quote_items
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
    cfg.service(list_supplier_quote_items);
    cfg.service(list_supplier_quote_items_by_supplier_quote);
    cfg.service(create_supplier_quote_item);
}
