#![allow(dead_code)]

use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;

use crate::models::supplier_quote_item::{NewSupplierQuoteItem, SupplierQuoteItem};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait ISupplierQuoteItemRepository: Send + Sync {
    async fn all(&self) -> QueryResult<Vec<SupplierQuoteItem>>;
    async fn list_by_quote_id(&self, quote_id: &Uuid) -> QueryResult<Vec<SupplierQuoteItem>>;
    async fn create(&self, item: &NewSupplierQuoteItem) -> QueryResult<SupplierQuoteItem>;
}
