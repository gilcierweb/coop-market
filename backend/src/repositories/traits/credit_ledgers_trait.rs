#![allow(dead_code)]

use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;

use crate::models::credit_ledger::{CreditLedger, NewCreditLedger};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait ICreditLedgerRepository: Send + Sync {
    async fn all(&self) -> QueryResult<Vec<CreditLedger>>;
    async fn find(&self, id: &Uuid) -> QueryResult<CreditLedger>;
    async fn find_by_member_id(&self, member_id: &Uuid) -> QueryResult<Option<CreditLedger>>;
    async fn create(&self, item: &NewCreditLedger) -> QueryResult<CreditLedger>;
}
