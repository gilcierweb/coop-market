use actix_web::{HttpResponse, get, post, web};
use uuid::Uuid;

use crate::authz::ability::{AbilityAction, AbilityResource, CurrentAbility};
use crate::errors::{AppError, AppResult};
use crate::models::credit_ledger::{CreditLedger, NewCreditLedger};
use crate::repositories::container::AppContainer;

fn map_db_error(error: diesel::result::Error, entity: &str) -> AppError {
    match error {
        diesel::result::Error::NotFound => AppError::NotFound(entity.to_string()),
        other => AppError::Database(other),
    }
}


#[utoipa::path(get, path = "/api/v1/admin/members/{member_id}/credit-ledgers", tag = "credit_ledgers", params(("member_id" = Uuid, Path, description = "Parent identifier")), responses((status = 200, description = "List of CreditLedger", body = Option<CreditLedger>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/members/{member_id}/credit-ledgers")]
pub async fn find_credit_ledger_by_member(ability: CurrentAbility, container: web::Data<AppContainer>, member_id: web::Path<Uuid>) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::CreditLedgers)?;
    let items = container.credit_ledgers.find_by_member_id(&member_id.into_inner()).await.map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(items))
}


#[utoipa::path(get, path = "/api/v1/admin/credit-ledgers/{id}", tag = "credit_ledgers", params(("id" = Uuid, Path, description = "Resource identifier")), responses((status = 200, description = "CreditLedger found", body = CreditLedger), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority"), (status = 404, description = "CreditLedger not found")), security(("bearer_auth" = [])))]
#[get("/credit-ledgers/{id}")]
pub async fn find_credit_ledger(ability: CurrentAbility, container: web::Data<AppContainer>, id: web::Path<Uuid>) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::CreditLedgers)?;
    let item = container.credit_ledgers.find(&id.into_inner()).await.map_err(|e| map_db_error(e, "CreditLedger"))?;
    Ok(HttpResponse::Ok().json(item))
}


#[utoipa::path(post, path = "/api/v1/admin/credit-ledgers", tag = "credit_ledgers", request_body = NewCreditLedger, responses((status = 201, description = "CreditLedger created", body = CreditLedger), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[post("/credit-ledgers")]
pub async fn create_credit_ledger(ability: CurrentAbility, container: web::Data<AppContainer>, body: web::Json<NewCreditLedger>) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Create, AbilityResource::CreditLedgers)?;
    let created = container.credit_ledgers.create(&body.into_inner()).await.map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(created))
}


pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(find_credit_ledger_by_member);
    cfg.service(find_credit_ledger);
    cfg.service(create_credit_ledger);
}
