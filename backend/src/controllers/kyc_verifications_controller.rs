use actix_web::{HttpResponse, get, post, web};
use uuid::Uuid;

use crate::authz::ability::{AbilityAction, AbilityResource, CurrentAbility};
use crate::errors::{AppError, AppResult};
use crate::models::kyc_verification::{KycVerification, NewKycVerification};
use crate::repositories::container::AppContainer;
use crate::utils::pagination::{PaginatedResponse, PaginationParams};

fn map_db_error(error: diesel::result::Error, entity: &str) -> AppError {
    match error {
        diesel::result::Error::NotFound => AppError::NotFound(entity.to_string()),
        other => AppError::Database(other),
    }
}

#[utoipa::path(get, path = "/api/v1/admin/members/{member_id}/kyc-verifications", tag = "kyc_verifications", params(("member_id" = Uuid, Path, description = "Parent identifier")), responses((status = 200, description = "List of KycVerification", body = Vec<KycVerification>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/members/{member_id}/kyc-verifications")]
pub async fn list_kyc_verifications_by_member(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    member_id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::KycVerifications)?;
    let items = container
        .kyc_verifications
        .list_by_member_id(&member_id.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(items))
}

#[utoipa::path(get, path = "/api/v1/admin/kyc-verifications/{id}", tag = "kyc_verifications", params(("id" = Uuid, Path, description = "Resource identifier")), responses((status = 200, description = "KycVerification found", body = KycVerification), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority"), (status = 404, description = "KycVerification not found")), security(("bearer_auth" = [])))]
#[get("/kyc-verifications/{id}")]
pub async fn find_kyc_verification(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::KycVerifications)?;
    let item = container
        .kyc_verifications
        .find(&id.into_inner())
        .await
        .map_err(|e| map_db_error(e, "KycVerification"))?;
    Ok(HttpResponse::Ok().json(item))
}

#[utoipa::path(post, path = "/api/v1/admin/kyc-verifications", tag = "kyc_verifications", request_body = NewKycVerification, responses((status = 201, description = "KycVerification created", body = KycVerification), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[post("/kyc-verifications")]
pub async fn create_kyc_verification(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    body: web::Json<NewKycVerification>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Create, AbilityResource::KycVerifications)?;
    let created = container
        .kyc_verifications
        .create(&body.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}

#[utoipa::path(get, path = "/api/v1/admin/kyc-verifications", tag = "kyc_verifications", params(("page" = Option<i64>, Query, description = "Page number (1-based)"), ("per_page" = Option<i64>, Query, description = "Items per page")), responses((status = 200, description = "Paginated list of KycVerification", body = PaginatedResponse<KycVerification>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/kyc-verifications")]
pub async fn list_kyc_verifications(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    pagination: web::Query<PaginationParams>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::KycVerifications)?;
    let params = pagination.into_inner().validated();
    let items = container
        .kyc_verifications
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
    cfg.service(list_kyc_verifications);
    cfg.service(list_kyc_verifications_by_member);
    cfg.service(find_kyc_verification);
    cfg.service(create_kyc_verification);
}
