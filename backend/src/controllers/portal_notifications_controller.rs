//! Member-facing notification endpoints of the portal.
//!
//! Every handler resolves the authenticated user from its JWT claims and only
//! ever reads or mutates that user's own notification rows. The portal never
//! exposes another member's notifications.

use actix_web::{HttpResponse, get, post, web};
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::models::notification::Notification;
use crate::repositories::container::AppContainer;

#[utoipa::path(
    get,
    path = "/api/v1/portal/notifications",
    tag = "portal_notifications",
    responses((status = 200, description = "Notifications of the caller", body = Vec<Notification>)),
    security(("bearer_auth" = []))
)]
#[get("/notifications")]
pub async fn list_notifications(
    user: AuthUser,
    container: web::Data<AppContainer>,
) -> AppResult<HttpResponse> {
    let user_id = user.claims().sub;
    let items = container
        .notifications
        .list_by_user_id(&user_id)
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(items))
}

#[utoipa::path(
    post,
    path = "/api/v1/portal/notifications/{id}/read",
    tag = "portal_notifications",
    params(("id" = Uuid, Path, description = "Notification identifier")),
    responses((status = 200, description = "Marked as read", body = Notification)),
    security(("bearer_auth" = []))
)]
#[post("/notifications/{id}/read")]
pub async fn mark_notification_read(
    user: AuthUser,
    container: web::Data<AppContainer>,
    id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    let user_id = user.claims().sub;
    let notification = container
        .notifications
        .mark_read(&id.into_inner(), &user_id)
        .await
        .map_err(|error| AppError::from_diesel(error, "Notification"))?;
    Ok(HttpResponse::Ok().json(notification))
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(list_notifications);
    cfg.service(mark_notification_read);
}
