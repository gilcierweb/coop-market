#![allow(dead_code)]

use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;

use crate::models::supplier_user::{NewSupplierUser, SupplierUser};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait ISupplierUserRepository: Send + Sync {
    async fn all(&self) -> QueryResult<Vec<SupplierUser>>;
    async fn find(&self, id: &Uuid) -> QueryResult<SupplierUser>;
    async fn find_by_user_id(&self, user_id: &Uuid) -> QueryResult<Option<SupplierUser>>;
    async fn create(&self, item: &NewSupplierUser) -> QueryResult<SupplierUser>;
}
