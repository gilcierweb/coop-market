#![allow(dead_code)]

use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;

use crate::models::unit::{NewUnit, Unit};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IUnitRepository: Send + Sync {
    async fn all(&self) -> QueryResult<Vec<Unit>>;
    async fn find(&self, id: &Uuid) -> QueryResult<Unit>;
    async fn create(&self, item: &NewUnit) -> QueryResult<Unit>;
}
