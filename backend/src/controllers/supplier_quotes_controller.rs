use actix_web::{HttpResponse, get, post, web};
use uuid::Uuid;

use crate::authz::ability::{AbilityAction, AbilityResource, CurrentAbility};
use crate::errors::{AppError, AppResult};
use crate::models::supplier_quote::{NewSupplierQuote, SupplierQuote};
use crate::repositories::container::AppContainer;
use crate::utils::pagination::{PaginatedResponse, PaginationParams};

fn map_db_error(error: diesel::result::Error, entity: &str) -> AppError {
    match error {
        diesel::result::Error::NotFound => AppError::NotFound(entity.to_string()),
        other => AppError::Database(other),
    }
}

#[utoipa::path(get, path = "/api/v1/admin/purchase-requests/{purchase_request_id}/supplier-quotes", tag = "supplier_quotes", params(("purchase_request_id" = Uuid, Path, description = "Parent identifier")), responses((status = 200, description = "List of SupplierQuote", body = Vec<SupplierQuote>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/purchase-requests/{purchase_request_id}/supplier-quotes")]
pub async fn list_supplier_quotes_by_purchase_request(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    purchase_request_id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::SupplierQuotes)?;
    let items = container
        .supplier_quotes
        .list_by_purchase_request_id(&purchase_request_id.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(items))
}

#[utoipa::path(get, path = "/api/v1/admin/supplier-quotes/{id}/detail", tag = "supplier_quotes", params(("id" = Uuid, Path, description = "Supplier quote identifier")), responses((status = 200, description = "Supplier quote with supplier, purchase request and enriched items", body = crate::services::supplier_quote_service::SupplierQuoteDetailResponse), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority"), (status = 404, description = "SupplierQuote not found")), security(("bearer_auth" = [])))]
#[get("/supplier-quotes/{id}/detail")]
pub async fn detail_supplier_quote(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    // The aggregate reads supplier, request and products under the parent
    // quote authority, so a role such as manager does not need every child
    // resource grant to open the detail screen.
    ability.authorize(AbilityAction::Read, AbilityResource::SupplierQuotes)?;
    let detail = container
        .supplier_quote_service
        .detail(id.into_inner())
        .await?;
    Ok(HttpResponse::Ok().json(detail))
}

#[utoipa::path(get, path = "/api/v1/admin/supplier-quotes/{id}", tag = "supplier_quotes", params(("id" = Uuid, Path, description = "Resource identifier")), responses((status = 200, description = "SupplierQuote found", body = SupplierQuote), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority"), (status = 404, description = "SupplierQuote not found")), security(("bearer_auth" = [])))]
#[get("/supplier-quotes/{id}")]
pub async fn find_supplier_quote(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::SupplierQuotes)?;
    let item = container
        .supplier_quotes
        .find(&id.into_inner())
        .await
        .map_err(|e| map_db_error(e, "SupplierQuote"))?;
    Ok(HttpResponse::Ok().json(item))
}

#[utoipa::path(post, path = "/api/v1/admin/supplier-quotes", tag = "supplier_quotes", request_body = NewSupplierQuote, responses((status = 201, description = "SupplierQuote created", body = SupplierQuote), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[post("/supplier-quotes")]
pub async fn create_supplier_quote(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    body: web::Json<NewSupplierQuote>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Create, AbilityResource::SupplierQuotes)?;
    let created = container
        .supplier_quotes
        .create(&body.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}

#[utoipa::path(get, path = "/api/v1/admin/supplier-quotes", tag = "supplier_quotes", params(("page" = Option<i64>, Query, description = "Page number (1-based)"), ("per_page" = Option<i64>, Query, description = "Items per page")), responses((status = 200, description = "Paginated list of SupplierQuote", body = PaginatedResponse<SupplierQuote>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/supplier-quotes")]
pub async fn list_supplier_quotes(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    pagination: web::Query<PaginationParams>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::SupplierQuotes)?;
    let params = pagination.into_inner().validated();
    let items = container
        .supplier_quotes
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
    cfg.service(list_supplier_quotes);
    cfg.service(list_supplier_quotes_by_purchase_request);
    cfg.service(detail_supplier_quote);
    cfg.service(find_supplier_quote);
    cfg.service(create_supplier_quote);
}
