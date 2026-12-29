#![allow(dead_code)]

use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;

use crate::models::push_device::{NewPushDevice, PushDevice};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IPushDeviceRepository: Send + Sync {
    async fn all(&self) -> QueryResult<Vec<PushDevice>>;
    async fn find(&self, id: &Uuid) -> QueryResult<PushDevice>;
    async fn list_by_user_id(&self, user_id: &Uuid) -> QueryResult<Vec<PushDevice>>;
    async fn find_by_push_token(&self, push_token: &str) -> QueryResult<Option<PushDevice>>;
    async fn create(&self, item: &NewPushDevice) -> QueryResult<PushDevice>;
}
