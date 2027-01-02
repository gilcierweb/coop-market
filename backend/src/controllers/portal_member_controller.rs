//! Member-facing statement and member-card endpoints of the portal.
//!
//! The statement balance is derived from the append-only financial entries,
//! never from the editable `credit_ledgers` projection, so a stale ledger row
//! can never misreport what the member owes. Both endpoints resolve the
//! authenticated user to its member record and only ever read that record.

use actix_web::{HttpResponse, get, web};
use serde::Serialize;
use utoipa::ToSchema;

use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::models::financial_entry::FinancialEntry;
use crate::models::unit::Unit;
use crate::repositories::container::AppContainer;
use crate::services::mutual_credit_service::computed_balance_cents;

use super::portal_common::require_member;

#[derive(Serialize, ToSchema)]
pub struct PortalStatementResponse {
    pub credit_limit_cents: i64,
    /// Derived from the financial entries, not the ledger projection.
    pub balance_cents: i64,
    pub entries: Vec<FinancialEntry>,
}

#[derive(Serialize, ToSchema)]
pub struct PortalMemberCardUnit {
    pub name: String,
    pub city: String,
    pub state: String,
}

#[derive(Serialize, ToSchema)]
pub struct PortalMemberCardResponse {
    pub membership_number: String,
    pub status: crate::models::member::MemberStatus,
    pub joined_at: Option<time::Date>,
    pub unit: PortalMemberCardUnit,
}

#[utoipa::path(
    get,
    path = "/api/v1/portal/statement",
    tag = "portal_member",
    responses((status = 200, description = "Credit statement of the caller", body = PortalStatementResponse)),
    security(("bearer_auth" = []))
)]
#[get("/statement")]
pub async fn find_own_statement(
    user: AuthUser,
    container: web::Data<AppContainer>,
) -> AppResult<HttpResponse> {
    let user_id = user.claims().sub;
    let member = require_member(&container, user_id).await?;

    let ledger = container
        .credit_ledgers
        .find_by_member_id(&member.id)
        .await
        .map_err(AppError::Database)?;
    let entries = container
        .financial_entries
        .list_by_member_id(&member.id)
        .await
        .map_err(AppError::Database)?;

    let response = PortalStatementResponse {
        credit_limit_cents: ledger.map(|ledger| ledger.credit_limit_cents).unwrap_or(0),
        balance_cents: computed_balance_cents(&entries)?,
        entries,
    };
    Ok(HttpResponse::Ok().json(response))
}

#[utoipa::path(
    get,
    path = "/api/v1/portal/member-card",
    tag = "portal_member",
    responses((status = 200, description = "Digital member card of the caller", body = PortalMemberCardResponse)),
    security(("bearer_auth" = []))
)]
#[get("/member-card")]
pub async fn find_own_member_card(
    user: AuthUser,
    container: web::Data<AppContainer>,
) -> AppResult<HttpResponse> {
    let user_id = user.claims().sub;
    let member = require_member(&container, user_id).await?;

    let unit: Unit = container
        .units
        .find(&member.unit_id)
        .await
        .map_err(|error| AppError::from_diesel(error, "Unit"))?;

    let response = PortalMemberCardResponse {
        membership_number: member.membership_number,
        status: member.status,
        joined_at: member.joined_at,
        unit: PortalMemberCardUnit {
            name: unit.name,
            city: unit.city,
            state: unit.state,
        },
    };
    Ok(HttpResponse::Ok().json(response))
}

#[derive(Serialize, ToSchema)]
pub struct PortalSurplusEstimateResponse {
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub period_start: time::OffsetDateTime,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub period_end: time::OffsetDateTime,
    pub member_volume_cents: i64,
    pub unit_total_volume_cents: i64,
}

#[utoipa::path(
    get,
    path = "/api/v1/portal/surpluses/estimate",
    tag = "portal_member",
    responses((status = 200, description = "Surplus volume estimate of the caller", body = PortalSurplusEstimateResponse)),
    security(("bearer_auth" = []))
)]
#[get("/surpluses/estimate")]
pub async fn estimate_surplus(
    user: AuthUser,
    container: web::Data<AppContainer>,
) -> AppResult<HttpResponse> {
    let user_id = user.claims().sub;
    let member = require_member(&container, user_id).await?;

    let volume = container
        .surplus_service
        .estimate_current_period_volume(member.id, member.unit_id)
        .await?;

    let response = PortalSurplusEstimateResponse {
        period_start: volume.period_start,
        period_end: volume.period_end,
        member_volume_cents: volume.member_volume_cents,
        unit_total_volume_cents: volume.unit_total_volume_cents,
    };
    Ok(HttpResponse::Ok().json(response))
}

#[utoipa::path(
    get,
    path = "/api/v1/portal/credit/balance-history",
    tag = "portal_member",
    responses((status = 200, description = "End-of-day credit balance of the caller", body = Vec<crate::services::dashboard_analytics_service::CreditBalancePoint>)),
    security(("bearer_auth" = []))
)]
#[get("/credit/balance-history")]
pub async fn credit_balance_history(
    user: AuthUser,
    container: web::Data<AppContainer>,
) -> AppResult<HttpResponse> {
    let member = require_member(&container, user.claims().sub).await?;
    // Six months covers the portal chart window without a query surface.
    const WINDOW_MONTHS: i64 = 6;
    let points = container
        .dashboard_analytics
        .credit_balance_history(member.id, WINDOW_MONTHS)
        .await?;
    Ok(HttpResponse::Ok().json(points))
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(find_own_statement);
    cfg.service(find_own_member_card);
    cfg.service(estimate_surplus);
    cfg.service(credit_balance_history);
}
