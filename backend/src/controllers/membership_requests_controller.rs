//! Administration endpoints for the membership application queue.
//!
//! The administration lists the applications and decides each one (approve or
//! reject) under the Members authority. Approval does not create the member
//! record here; that stays in the existing members flow. The decision is a
//! single guarded UPDATE, so a request that is no longer pending can never be
//! decided twice.

use actix_web::{HttpResponse, get, post, web};
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

use crate::authz::ability::{AbilityAction, AbilityResource, CurrentAbility};
use crate::errors::{AppError, AppResult};
use crate::models::membership_request::{MembershipRequest, MembershipRequestStatus};
use crate::repositories::container::AppContainer;
use crate::utils::pagination::{PaginatedResponse, PaginationParams};
use crate::utils::validation::first_validation_error_message;

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct RejectMembershipRequest {
    /// Optional explanation stored with the rejection and shown to the
    /// candidate.
    #[validate(length(max = 255, message = "membership.validation.reason_invalid"))]
    pub reason: Option<String>,
}

#[utoipa::path(get, path = "/api/v1/admin/membership-requests", tag = "membership_requests", params(("page" = Option<i64>, Query, description = "Page number (1-based)"), ("per_page" = Option<i64>, Query, description = "Items per page")), responses((status = 200, description = "Paginated list of MembershipRequest", body = PaginatedResponse<MembershipRequest>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/membership-requests")]
pub async fn list_requests(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    pagination: web::Query<PaginationParams>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Members)?;
    let params = pagination.into_inner().validated();
    let items = container
        .membership_requests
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

#[utoipa::path(post, path = "/api/v1/admin/membership-requests/{id}/approve", tag = "membership_requests", params(("id" = Uuid, Path, description = "Resource identifier")), responses((status = 200, description = "Application approved", body = MembershipRequest), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority"), (status = 422, description = "Application is no longer pending")), security(("bearer_auth" = [])))]
#[post("/membership-requests/{id}/approve")]
pub async fn approve_request(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    decide(
        &ability,
        &container,
        id.into_inner(),
        MembershipRequestStatus::Approved,
        None,
    )
    .await
}

#[utoipa::path(post, path = "/api/v1/admin/membership-requests/{id}/reject", tag = "membership_requests", params(("id" = Uuid, Path, description = "Resource identifier")), request_body = RejectMembershipRequest, responses((status = 200, description = "Application rejected", body = MembershipRequest), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority"), (status = 422, description = "Application is no longer pending")), security(("bearer_auth" = [])))]
#[post("/membership-requests/{id}/reject")]
pub async fn reject_request(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    id: web::Path<Uuid>,
    body: web::Json<RejectMembershipRequest>,
) -> AppResult<HttpResponse> {
    body.validate()
        .map_err(|error| AppError::Validation(first_validation_error_message(&error)))?;
    let reason = body.reason.clone().filter(|value| !value.trim().is_empty());
    decide(
        &ability,
        &container,
        id.into_inner(),
        MembershipRequestStatus::Rejected,
        reason,
    )
    .await
}

/// Shared decision core: authorizes once, then performs the single guarded
/// UPDATE. A row that is not pending matches nothing and surfaces as a
/// validation error instead of a silent double decision.
async fn decide(
    ability: &CurrentAbility,
    container: &AppContainer,
    id: Uuid,
    status: MembershipRequestStatus,
    rejection_reason: Option<String>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Update, AbilityResource::Members)?;
    let decided = container
        .membership_requests
        .record_decision(&id, status, ability.subject(), rejection_reason)
        .await;
    match decided {
        Ok(request) => Ok(HttpResponse::Ok().json(request)),
        // The guarded UPDATE matches no row both when the id is absent and
        // when the request is already decided. A single UPDATE cannot tell the
        // two apart, and both mean "this cannot be decided now", so they share
        // the 422 documented in the OpenAPI contract instead of a 404 that
        // would wrongly suggest the endpoint was reached with a live request.
        Err(diesel::result::Error::NotFound) => Err(AppError::Validation(
            "only a pending membership application can be decided".to_string(),
        )),
        Err(other) => Err(AppError::Database(other)),
    }
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(list_requests);
    cfg.service(approve_request);
    cfg.service(reject_request);
}
