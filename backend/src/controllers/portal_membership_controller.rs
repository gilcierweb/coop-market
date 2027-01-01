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
use validator::Validate;

use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::models::membership_request::{
    MembershipRequest, MembershipRequestStatus, NewMembershipRequest,
};
use crate::repositories::container::AppContainer;
use crate::utils::validation::first_validation_error_message;

/// The message for the "already has a pending application" condition, shared
/// by the controller check and the database unique-index safety net. A
/// function because the translation resolves at request time, not compile time.
fn pending_application_exists() -> String {
    t!("membership.pending_exists").into_owned()
}

/// The full name is required and must carry a real value: a whitespace-only
/// name would trim to empty. The length check runs on the trimmed value so it
/// matches what the handler stores and what the client validates.
fn validate_full_name(full_name: &str) -> Result<(), validator::ValidationError> {
    let trimmed = full_name.trim();
    if trimmed.is_empty() || trimmed.chars().count() > 120 {
        let mut error = validator::ValidationError::new("membership.validation.full_name_invalid");
        error.message = Some("membership.validation.full_name_invalid".into());
        return Err(error);
    }
    Ok(())
}

/// Maps a create failure: the partial unique index that enforces one pending
/// application per candidate surfaces as the same 422 the controller check
/// returns; any other database error stays a 500.
fn create_error(error: diesel::result::Error) -> AppError {
    match error {
        diesel::result::Error::DatabaseError(
            diesel::result::DatabaseErrorKind::UniqueViolation,
            ref inner,
        ) if inner.constraint_name() == Some("idx_membership_requests_one_pending") => {
            AppError::Validation(pending_application_exists())
        },
        other => AppError::Database(other),
    }
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateMembershipRequest {
    pub unit_id: Uuid,
    #[validate(custom(
        function = "validate_full_name",
        message = "membership.validation.full_name_invalid"
    ))]
    pub full_name: String,
    #[validate(length(max = 30, message = "membership.validation.phone_invalid"))]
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
    body.validate()
        .map_err(|error| AppError::Validation(first_validation_error_message(&error)))?;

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
            t!("membership.already_member").into_owned(),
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
        return Err(AppError::Validation(pending_application_exists()));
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
        .map_err(create_error)?;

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
