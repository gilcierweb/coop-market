#![allow(dead_code)]

use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;

use crate::models::supplier_quote::{NewSupplierQuote, SupplierQuote};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait ISupplierQuoteRepository: Send + Sync {
    async fn all(&self) -> QueryResult<Vec<SupplierQuote>>;
    async fn find(&self, id: &Uuid) -> QueryResult<SupplierQuote>;
    async fn list_by_purchase_request_id(
        &self,
        purchase_request_id: &Uuid,
    ) -> QueryResult<Vec<SupplierQuote>>;
    async fn create(&self, item: &NewSupplierQuote) -> QueryResult<SupplierQuote>;
}
