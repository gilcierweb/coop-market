use actix_web::{HttpResponse, get, post, web};
use uuid::Uuid;

use crate::authz::ability::{AbilityAction, AbilityResource, CurrentAbility};
use crate::errors::{AppError, AppResult};
use crate::models::member::{Member, NewMember};
use crate::repositories::container::AppContainer;
use crate::services::dashboard_analytics_service::MemberStatusCount;
use crate::utils::pagination::{PaginatedResponse, PaginationParams};

fn map_db_error(error: diesel::result::Error, entity: &str) -> AppError {
    match error {
        diesel::result::Error::NotFound => AppError::NotFound(entity.to_string()),
        other => AppError::Database(other),
    }
}

#[utoipa::path(get, path = "/api/v1/admin/users/{user_id}/members", tag = "members", params(("user_id" = Uuid, Path, description = "Parent identifier")), responses((status = 200, description = "List of Member", body = Option<Member>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/users/{user_id}/members")]
pub async fn find_member_by_user(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    user_id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Members)?;
    let items = container
        .members
        .find_by_user_id(&user_id.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(items))
}

#[utoipa::path(get, path = "/api/v1/admin/members/{id}", tag = "members", params(("id" = Uuid, Path, description = "Resource identifier")), responses((status = 200, description = "Member found", body = Member), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority"), (status = 404, description = "Member not found")), security(("bearer_auth" = [])))]
#[get("/members/{id}")]
pub async fn find_member(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Members)?;
    let item = container
        .members
        .find(&id.into_inner())
        .await
        .map_err(|e| map_db_error(e, "Member"))?;
    Ok(HttpResponse::Ok().json(item))
}

#[utoipa::path(post, path = "/api/v1/admin/members", tag = "members", request_body = NewMember, responses((status = 201, description = "Member created", body = Member), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[post("/members")]
pub async fn create_member(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    body: web::Json<NewMember>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Create, AbilityResource::Members)?;
    let created = container
        .members
        .create(&body.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}

#[utoipa::path(get, path = "/api/v1/admin/members", tag = "members", params(("page" = Option<i64>, Query, description = "Page number (1-based)"), ("per_page" = Option<i64>, Query, description = "Items per page")), responses((status = 200, description = "Paginated list of Member", body = PaginatedResponse<Member>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/members")]
pub async fn list_members(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    pagination: web::Query<PaginationParams>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Members)?;
    let params = pagination.into_inner().validated();
    let items = container.members.all().await.map_err(AppError::Database)?;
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
#[utoipa::path(get, path = "/api/v1/admin/members/analytics", tag = "members", responses((status = 200, description = "Member counts by status", body = Vec<MemberStatusCount>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/members/analytics")]
pub async fn analytics_members(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Members)?;
    let counts = container.dashboard_analytics.members_by_status().await?;
    Ok(HttpResponse::Ok().json(counts))
}

pub fn config(cfg: &mut web::ServiceConfig) {
    // The static analytics route registers before the dynamic /members/{id}
    // one, or actix sends /members/analytics to the UUID path parser.
    cfg.service(analytics_members);
    cfg.service(list_members);
    cfg.service(find_member_by_user);
    cfg.service(find_member);
    cfg.service(create_member);
}
