#![allow(dead_code)]

use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;

use crate::models::product::{NewProduct, Product};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IProductRepository: Send + Sync {
    async fn all(&self) -> QueryResult<Vec<Product>>;
    async fn find(&self, id: &Uuid) -> QueryResult<Product>;
    async fn list_by_unit_id(&self, unit_id: &Uuid) -> QueryResult<Vec<Product>>;
    async fn create(&self, item: &NewProduct) -> QueryResult<Product>;
}
