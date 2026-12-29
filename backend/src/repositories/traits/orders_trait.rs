#![allow(dead_code)]

use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;

use crate::models::order::{NewOrder, Order};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IOrderRepository: Send + Sync {
    async fn all(&self) -> QueryResult<Vec<Order>>;
    async fn find(&self, id: &Uuid) -> QueryResult<Order>;
    async fn list_by_member_id(&self, member_id: &Uuid) -> QueryResult<Vec<Order>>;
    async fn create(&self, item: &NewOrder) -> QueryResult<Order>;
}
