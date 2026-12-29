#![allow(dead_code)]

use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;

use crate::models::category::{Category, NewCategory};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait ICategoryRepository: Send + Sync {
    async fn all(&self) -> QueryResult<Vec<Category>>;
    async fn find(&self, id: &Uuid) -> QueryResult<Category>;
    async fn create(&self, item: &NewCategory) -> QueryResult<Category>;
}
