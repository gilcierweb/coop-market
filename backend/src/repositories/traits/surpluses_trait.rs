#![allow(dead_code)]

use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;

use crate::models::surplus::{NewSurplus, Surplus};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait ISurplusRepository: Send + Sync {
    async fn all(&self) -> QueryResult<Vec<Surplus>>;
    async fn find(&self, id: &Uuid) -> QueryResult<Surplus>;
    async fn list_by_unit_id(&self, unit_id: &Uuid) -> QueryResult<Vec<Surplus>>;
    async fn create(&self, item: &NewSurplus) -> QueryResult<Surplus>;
}
