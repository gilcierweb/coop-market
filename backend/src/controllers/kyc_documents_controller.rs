use actix_web::{HttpResponse, get, post, web};
use uuid::Uuid;

use crate::authz::ability::{AbilityAction, AbilityResource, CurrentAbility};
use crate::errors::{AppError, AppResult};
use crate::models::kyc_document::{KycDocument, NewKycDocument};
use crate::repositories::container::AppContainer;
use crate::utils::pagination::{PaginatedResponse, PaginationParams};

fn map_db_error(error: diesel::result::Error, entity: &str) -> AppError {
    match error {
        diesel::result::Error::NotFound => AppError::NotFound(entity.to_string()),
        other => AppError::Database(other),
    }
}

#[utoipa::path(get, path = "/api/v1/admin/kyc-verifications/{kyc_verification_id}/kyc-documents", tag = "kyc_documents", params(("kyc_verification_id" = Uuid, Path, description = "Parent identifier")), responses((status = 200, description = "List of KycDocument", body = Vec<KycDocument>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/kyc-verifications/{kyc_verification_id}/kyc-documents")]
pub async fn list_kyc_documents_by_kyc_verification(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    kyc_verification_id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::KycDocuments)?;
    let items = container
        .kyc_documents
        .list_by_verification_id(&kyc_verification_id.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(items))
}

#[utoipa::path(get, path = "/api/v1/admin/kyc-documents/{id}", tag = "kyc_documents", params(("id" = Uuid, Path, description = "Resource identifier")), responses((status = 200, description = "KycDocument found", body = KycDocument), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority"), (status = 404, description = "KycDocument not found")), security(("bearer_auth" = [])))]
#[get("/kyc-documents/{id}")]
pub async fn find_kyc_document(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::KycDocuments)?;
    let item = container
        .kyc_documents
        .find(&id.into_inner())
        .await
        .map_err(|e| map_db_error(e, "KycDocument"))?;
    Ok(HttpResponse::Ok().json(item))
}

#[utoipa::path(post, path = "/api/v1/admin/kyc-documents", tag = "kyc_documents", request_body = NewKycDocument, responses((status = 201, description = "KycDocument created", body = KycDocument), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[post("/kyc-documents")]
pub async fn create_kyc_document(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    body: web::Json<NewKycDocument>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Create, AbilityResource::KycDocuments)?;
    let created = container
        .kyc_documents
        .create(&body.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}

#[utoipa::path(get, path = "/api/v1/admin/kyc-documents", tag = "kyc_documents", params(("page" = Option<i64>, Query, description = "Page number (1-based)"), ("per_page" = Option<i64>, Query, description = "Items per page")), responses((status = 200, description = "Paginated list of KycDocument", body = PaginatedResponse<KycDocument>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/kyc-documents")]
pub async fn list_kyc_documents(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    pagination: web::Query<PaginationParams>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::KycDocuments)?;
    let params = pagination.into_inner().validated();
    let items = container
        .kyc_documents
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
    cfg.service(list_kyc_documents);
    cfg.service(list_kyc_documents_by_kyc_verification);
    cfg.service(find_kyc_document);
    cfg.service(create_kyc_document);
}
