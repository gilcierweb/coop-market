#![allow(dead_code)]

use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;

use crate::models::product::{NewProduct, Product, UpdateProduct};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IProductRepository: Send + Sync {
    async fn all(&self) -> QueryResult<Vec<Product>>;
    async fn find(&self, id: &Uuid) -> QueryResult<Product>;
    async fn list_by_unit_id(&self, unit_id: &Uuid) -> QueryResult<Vec<Product>>;
    /// Public catalog search: only active products, filtered by optional unit,
    /// category and name fragment, with database-level pagination. Returns the
    /// page rows and the total count of the same filtered set.
    async fn search_catalog(
        &self,
        unit_id: Option<Uuid>,
        category_id: Option<Uuid>,
        search: Option<String>,
        limit: i64,
        offset: i64,
    ) -> QueryResult<(Vec<Product>, i64)>;
    async fn create(&self, item: &NewProduct) -> QueryResult<Product>;
    /// Full-form update of the editable product columns. The stock balance is
    /// not part of the changeset; it moves through stock movements.
    async fn update(&self, id: &Uuid, item: &UpdateProduct) -> QueryResult<Product>;
}
