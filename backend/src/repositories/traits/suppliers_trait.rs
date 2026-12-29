#![allow(dead_code)]

use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;

use crate::models::supplier::{NewSupplier, Supplier};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait ISupplierRepository: Send + Sync {
    async fn all(&self) -> QueryResult<Vec<Supplier>>;
    async fn find(&self, id: &Uuid) -> QueryResult<Supplier>;
    async fn create(&self, item: &NewSupplier) -> QueryResult<Supplier>;
}
