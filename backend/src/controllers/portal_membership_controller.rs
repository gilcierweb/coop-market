//! Candidate-facing membership application endpoints of the portal.
//!
//! Unlike the other portal controllers these do NOT require a member record:
//! an application is precisely how a non-member asks to become one. Any
//! authenticated user may apply; the domain rules (not already a member, only
//! one pending application at a time) are enforced here.

use actix_web::{HttpResponse, get, post, web};
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::models::membership_request::{
    MembershipRequest, MembershipRequestStatus, NewMembershipRequest,
};
use crate::repositories::container::AppContainer;

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateMembershipRequest {
    pub unit_id: Uuid,
    pub full_name: String,
    pub phone: Option<String>,
    pub message: Option<String>,
}

#[utoipa::path(
    post,
    path = "/api/v1/portal/membership-requests",
    tag = "portal_membership",
    request_body = CreateMembershipRequest,
    responses(
        (status = 201, description = "Application submitted", body = MembershipRequest),
        (status = 401, description = "Authentication required"),
        (status = 422, description = "Already a member or a pending application exists")
    ),
    security(("bearer_auth" = []))
)]
#[post("/membership-requests")]
pub async fn create_request(
    user: AuthUser,
    container: web::Data<AppContainer>,
    body: web::Json<CreateMembershipRequest>,
) -> AppResult<HttpResponse> {
    let user_id = user.claims().sub;

    // An existing member does not apply; they already hold the record.
    if container
        .members
        .find_by_user_id(&user_id)
        .await
        .map_err(AppError::Database)?
        .is_some()
    {
        return Err(AppError::Validation(
            "this account is already a cooperative member".to_string(),
        ));
    }

    // Only one application may be pending per candidate at a time.
    let existing = container
        .membership_requests
        .list_by_user_id(&user_id)
        .await
        .map_err(AppError::Database)?;
    if existing
        .iter()
        .any(|request| request.status == MembershipRequestStatus::Pending)
    {
        return Err(AppError::Validation(
            "this account already has a pending membership application".to_string(),
        ));
    }

    let created = container
        .membership_requests
        .create(&NewMembershipRequest {
            user_id,
            unit_id: body.unit_id,
            full_name: body.full_name.trim().to_string(),
            phone: body.phone.clone(),
            message: body.message.clone(),
        })
        .await
        .map_err(AppError::Database)?;

    Ok(HttpResponse::Created().json(created))
}

#[utoipa::path(
    get,
    path = "/api/v1/portal/membership-requests",
    tag = "portal_membership",
    responses((status = 200, description = "Applications of the caller", body = Vec<MembershipRequest>)),
    security(("bearer_auth" = []))
)]
#[get("/membership-requests")]
pub async fn list_my_requests(
    user: AuthUser,
    container: web::Data<AppContainer>,
) -> AppResult<HttpResponse> {
    let items = container
        .membership_requests
        .list_by_user_id(&user.claims().sub)
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(items))
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(create_request);
    cfg.service(list_my_requests);
}
