#![allow(dead_code)]

use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;

use crate::models::financial_entry::{FinancialEntry, NewFinancialEntry};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IFinancialEntryRepository: Send + Sync {
    async fn all(&self) -> QueryResult<Vec<FinancialEntry>>;
    async fn find(&self, id: &Uuid) -> QueryResult<FinancialEntry>;
    async fn list_by_member_id(&self, member_id: &Uuid) -> QueryResult<Vec<FinancialEntry>>;
    async fn create(&self, item: &NewFinancialEntry) -> QueryResult<FinancialEntry>;
}
