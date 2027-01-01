#![allow(dead_code)]

use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;

use crate::models::notification::{NewNotification, Notification};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait INotificationRepository: Send + Sync {
    async fn all(&self) -> QueryResult<Vec<Notification>>;
    async fn find(&self, id: &Uuid) -> QueryResult<Notification>;
    async fn list_by_user_id(&self, user_id: &Uuid) -> QueryResult<Vec<Notification>>;
    async fn create(&self, item: &NewNotification) -> QueryResult<Notification>;
    /// Marks one of the user's own notifications as read. Scoped by both the
    /// notification id and the owner so the portal can never touch another
    /// member's row; returns `NotFound` when the pair does not match.
    async fn mark_read(&self, id: &Uuid, user_id: &Uuid) -> QueryResult<Notification>;
}
