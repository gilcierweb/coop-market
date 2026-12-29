#![allow(dead_code)]

use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;

use crate::models::payment::{NewPayment, Payment};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IPaymentRepository: Send + Sync {
    async fn all(&self) -> QueryResult<Vec<Payment>>;
    async fn find(&self, id: &Uuid) -> QueryResult<Payment>;
    async fn list_by_member_id(&self, member_id: &Uuid) -> QueryResult<Vec<Payment>>;
    async fn create(&self, item: &NewPayment) -> QueryResult<Payment>;
}
