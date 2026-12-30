use actix_web::{HttpResponse, get, post, web};
use uuid::Uuid;

use crate::authz::ability::{AbilityAction, AbilityResource, CurrentAbility};
use crate::errors::{AppError, AppResult};
use crate::models::payment::{NewPayment, Payment};
use crate::repositories::container::AppContainer;
use crate::utils::pagination::{PaginatedResponse, PaginationParams};

fn map_db_error(error: diesel::result::Error, entity: &str) -> AppError {
    match error {
        diesel::result::Error::NotFound => AppError::NotFound(entity.to_string()),
        other => AppError::Database(other),
    }
}

#[utoipa::path(get, path = "/api/v1/admin/members/{member_id}/payments", tag = "payments", params(("member_id" = Uuid, Path, description = "Parent identifier")), responses((status = 200, description = "List of Payment", body = Vec<Payment>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/members/{member_id}/payments")]
pub async fn list_payments_by_member(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    member_id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Payments)?;
    let items = container
        .payments
        .list_by_member_id(&member_id.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(items))
}

#[utoipa::path(get, path = "/api/v1/admin/payments/{id}", tag = "payments", params(("id" = Uuid, Path, description = "Resource identifier")), responses((status = 200, description = "Payment found", body = Payment), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority"), (status = 404, description = "Payment not found")), security(("bearer_auth" = [])))]
#[get("/payments/{id}")]
pub async fn find_payment(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Payments)?;
    let item = container
        .payments
        .find(&id.into_inner())
        .await
        .map_err(|e| map_db_error(e, "Payment"))?;
    Ok(HttpResponse::Ok().json(item))
}

#[utoipa::path(post, path = "/api/v1/admin/payments", tag = "payments", request_body = NewPayment, responses((status = 201, description = "Payment created", body = Payment), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[post("/payments")]
pub async fn create_payment(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    body: web::Json<NewPayment>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Create, AbilityResource::Payments)?;
    let created = container
        .payments
        .create(&body.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}

#[utoipa::path(get, path = "/api/v1/admin/payments", tag = "payments", params(("page" = Option<i64>, Query, description = "Page number (1-based)"), ("per_page" = Option<i64>, Query, description = "Items per page")), responses((status = 200, description = "Paginated list of Payment", body = PaginatedResponse<Payment>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/payments")]
pub async fn list_payments(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    pagination: web::Query<PaginationParams>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Payments)?;
    let params = pagination.into_inner().validated();
    let items = container.payments.all().await.map_err(AppError::Database)?;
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
    cfg.service(list_payments);
    cfg.service(list_payments_by_member);
    cfg.service(find_payment);
    cfg.service(create_payment);
}
