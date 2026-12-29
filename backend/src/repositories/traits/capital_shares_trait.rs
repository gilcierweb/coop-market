#![allow(dead_code)]

use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;

use crate::models::capital_share::{CapitalShare, NewCapitalShare};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait ICapitalShareRepository: Send + Sync {
    async fn all(&self) -> QueryResult<Vec<CapitalShare>>;
    async fn find(&self, id: &Uuid) -> QueryResult<CapitalShare>;
    async fn list_by_member_id(&self, member_id: &Uuid) -> QueryResult<Vec<CapitalShare>>;
    async fn create(&self, item: &NewCapitalShare) -> QueryResult<CapitalShare>;
}
