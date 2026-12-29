#![allow(dead_code)]

use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;

use crate::models::member::{Member, NewMember};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IMemberRepository: Send + Sync {
    async fn all(&self) -> QueryResult<Vec<Member>>;
    async fn find(&self, id: &Uuid) -> QueryResult<Member>;
    async fn find_by_user_id(&self, user_id: &Uuid) -> QueryResult<Option<Member>>;
    async fn create(&self, item: &NewMember) -> QueryResult<Member>;
}
