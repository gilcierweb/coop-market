#![allow(dead_code)]

use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;

use crate::models::purchase_request::{NewPurchaseRequest, PurchaseRequest};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IPurchaseRequestRepository: Send + Sync {
    async fn all(&self) -> QueryResult<Vec<PurchaseRequest>>;
    async fn find(&self, id: &Uuid) -> QueryResult<PurchaseRequest>;
    async fn create(&self, item: &NewPurchaseRequest) -> QueryResult<PurchaseRequest>;
}
