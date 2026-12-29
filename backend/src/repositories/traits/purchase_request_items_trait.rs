#![allow(dead_code)]

use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;

use crate::models::purchase_request_item::{NewPurchaseRequestItem, PurchaseRequestItem};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IPurchaseRequestItemRepository: Send + Sync {
    async fn all(&self) -> QueryResult<Vec<PurchaseRequestItem>>;
    async fn list_by_purchase_request_id(
        &self,
        purchase_request_id: &Uuid,
    ) -> QueryResult<Vec<PurchaseRequestItem>>;
    async fn create(&self, item: &NewPurchaseRequestItem) -> QueryResult<PurchaseRequestItem>;
}
