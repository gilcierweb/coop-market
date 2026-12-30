use actix_web::{HttpResponse, get, post, web};
use uuid::Uuid;

use crate::authz::ability::{AbilityAction, AbilityResource, CurrentAbility};
use crate::errors::{AppError, AppResult};
use crate::models::oauth_identity::{NewOAuthIdentity, OAuthIdentity};
use crate::repositories::container::AppContainer;
use crate::utils::pagination::{PaginatedResponse, PaginationParams};

fn map_db_error(error: diesel::result::Error, entity: &str) -> AppError {
    match error {
        diesel::result::Error::NotFound => AppError::NotFound(entity.to_string()),
        other => AppError::Database(other),
    }
}

#[utoipa::path(get, path = "/api/v1/admin/users/{user_id}/oauth-identities", tag = "oauth_identities", params(("user_id" = Uuid, Path, description = "Parent identifier")), responses((status = 200, description = "List of OAuthIdentity", body = Vec<OAuthIdentity>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/users/{user_id}/oauth-identities")]
pub async fn list_oauth_identities_by_user(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    user_id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::OAuthIdentities)?;
    let items = container
        .oauth_identities
        .list_by_user_id(&user_id.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(items))
}

#[utoipa::path(get, path = "/api/v1/admin/oauth-identities/{id}", tag = "oauth_identities", params(("id" = Uuid, Path, description = "Resource identifier")), responses((status = 200, description = "OAuthIdentity found", body = OAuthIdentity), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority"), (status = 404, description = "OAuthIdentity not found")), security(("bearer_auth" = [])))]
#[get("/oauth-identities/{id}")]
pub async fn find_oauth_identity(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::OAuthIdentities)?;
    let item = container
        .oauth_identities
        .find(&id.into_inner())
        .await
        .map_err(|e| map_db_error(e, "OAuthIdentity"))?;
    Ok(HttpResponse::Ok().json(item))
}

#[utoipa::path(post, path = "/api/v1/admin/oauth-identities", tag = "oauth_identities", request_body = NewOAuthIdentity, responses((status = 201, description = "OAuthIdentity created", body = OAuthIdentity), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[post("/oauth-identities")]
pub async fn create_oauth_identity(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    body: web::Json<NewOAuthIdentity>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Create, AbilityResource::OAuthIdentities)?;
    let created = container
        .oauth_identities
        .create(&body.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}

#[utoipa::path(get, path = "/api/v1/admin/oauth-identities", tag = "oauth_identities", params(("page" = Option<i64>, Query, description = "Page number (1-based)"), ("per_page" = Option<i64>, Query, description = "Items per page")), responses((status = 200, description = "Paginated list of OAuthIdentity", body = PaginatedResponse<OAuthIdentity>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/oauth-identities")]
pub async fn list_oauth_identities(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    pagination: web::Query<PaginationParams>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::OAuthIdentities)?;
    let params = pagination.into_inner().validated();
    let items = container
        .oauth_identities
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
    cfg.service(list_oauth_identities);
    cfg.service(list_oauth_identities_by_user);
    cfg.service(find_oauth_identity);
    cfg.service(create_oauth_identity);
}
