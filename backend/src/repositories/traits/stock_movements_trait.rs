#![allow(dead_code)]

use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;

use crate::models::stock_movement::{NewStockMovement, StockMovement};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IStockMovementRepository: Send + Sync {
    async fn all(&self) -> QueryResult<Vec<StockMovement>>;
    async fn list_by_product_id(&self, product_id: &Uuid) -> QueryResult<Vec<StockMovement>>;
    async fn create(&self, item: &NewStockMovement) -> QueryResult<StockMovement>;
}
