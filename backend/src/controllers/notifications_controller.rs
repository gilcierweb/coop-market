use actix_web::{HttpResponse, get, post, web};
use uuid::Uuid;

use crate::authz::ability::{AbilityAction, AbilityResource, CurrentAbility};
use crate::errors::{AppError, AppResult};
use crate::models::notification::{NewNotification, Notification};
use crate::repositories::container::AppContainer;
use crate::utils::pagination::{PaginatedResponse, PaginationParams};

fn map_db_error(error: diesel::result::Error, entity: &str) -> AppError {
    match error {
        diesel::result::Error::NotFound => AppError::NotFound(entity.to_string()),
        other => AppError::Database(other),
    }
}

#[utoipa::path(get, path = "/api/v1/admin/users/{user_id}/notifications", tag = "notifications", params(("user_id" = Uuid, Path, description = "Parent identifier")), responses((status = 200, description = "List of Notification", body = Vec<Notification>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/users/{user_id}/notifications")]
pub async fn list_notifications_by_user(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    user_id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Notifications)?;
    let items = container
        .notifications
        .list_by_user_id(&user_id.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(items))
}

#[utoipa::path(get, path = "/api/v1/admin/notifications/{id}", tag = "notifications", params(("id" = Uuid, Path, description = "Resource identifier")), responses((status = 200, description = "Notification found", body = Notification), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority"), (status = 404, description = "Notification not found")), security(("bearer_auth" = [])))]
#[get("/notifications/{id}")]
pub async fn find_notification(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Notifications)?;
    let item = container
        .notifications
        .find(&id.into_inner())
        .await
        .map_err(|e| map_db_error(e, "Notification"))?;
    Ok(HttpResponse::Ok().json(item))
}

#[utoipa::path(post, path = "/api/v1/admin/notifications", tag = "notifications", request_body = NewNotification, responses((status = 201, description = "Notification created", body = Notification), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[post("/notifications")]
pub async fn create_notification(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    body: web::Json<NewNotification>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Create, AbilityResource::Notifications)?;
    let created = container
        .notifications
        .create(&body.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}

#[utoipa::path(get, path = "/api/v1/admin/notifications", tag = "notifications", params(("page" = Option<i64>, Query, description = "Page number (1-based)"), ("per_page" = Option<i64>, Query, description = "Items per page")), responses((status = 200, description = "Paginated list of Notification", body = PaginatedResponse<Notification>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/notifications")]
pub async fn list_notifications(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    pagination: web::Query<PaginationParams>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Notifications)?;
    let params = pagination.into_inner().validated();
    let items = container
        .notifications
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
    cfg.service(list_notifications);
    cfg.service(list_notifications_by_user);
    cfg.service(find_notification);
    cfg.service(create_notification);
}
