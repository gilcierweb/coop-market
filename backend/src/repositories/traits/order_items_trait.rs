#![allow(dead_code)]

use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;

use crate::models::order_item::{NewOrderItem, OrderItem};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IOrderItemRepository: Send + Sync {
    async fn all(&self) -> QueryResult<Vec<OrderItem>>;
    async fn list_by_order_id(&self, order_id: &Uuid) -> QueryResult<Vec<OrderItem>>;
    async fn create(&self, item: &NewOrderItem) -> QueryResult<OrderItem>;
}
