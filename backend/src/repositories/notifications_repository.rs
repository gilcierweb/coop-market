use diesel::QueryResult;
use diesel::{ExpressionMethods, OptionalExtension, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::notifications as table;
use crate::models::notification::{NewNotification, Notification};
pub use crate::repositories::traits::notifications_trait::INotificationRepository;

pub struct NotificationsRepository {
    db: DBPool,
}

impl NotificationsRepository {
    pub fn new(pool: DBPool) -> Self {
        Self { db: pool }
    }
}

#[async_trait::async_trait]
impl INotificationRepository for NotificationsRepository {
    async fn all(&self) -> QueryResult<Vec<Notification>> {
        self.db
            .run(|conn| {
                Box::pin(async move {
                    table::table
                        .order(table::created_at.desc())
                        .load::<Notification>(conn)
                        .await
                })
            })
            .await
    }

    async fn find(&self, id: &Uuid) -> QueryResult<Notification> {
        let id = *id;
        self.db
            .run(move |conn| {
                Box::pin(async move { table::table.find(id).first::<Notification>(conn).await })
            })
            .await
    }

    async fn list_by_user_id(&self, user_id: &Uuid) -> QueryResult<Vec<Notification>> {
        let user_id = *user_id;
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    table::table
                        .filter(table::user_id.eq(user_id))
                        .order(table::created_at.desc())
                        .load::<Notification>(conn)
                        .await
                })
            })
            .await
    }

    async fn create(&self, item: &NewNotification) -> QueryResult<Notification> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(table::table)
                        .values(&item)
                        .returning(Notification::as_returning())
                        .get_result(conn)
                        .await
                })
            })
            .await
    }

    async fn mark_read(&self, id: &Uuid, user_id: &Uuid) -> QueryResult<Notification> {
        let id = *id;
        let user_id = *user_id;
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    // Only an unread row of the caller matches, so the first
                    // read timestamp is never overwritten by a repeat call.
                    let updated = diesel::update(
                        table::table
                            .find(id)
                            .filter(table::user_id.eq(user_id))
                            .filter(table::read_at.is_null()),
                    )
                    .set((
                        table::status.eq(crate::models::notification::NotificationStatus::Read),
                        table::read_at.eq(Some(time::OffsetDateTime::now_utc())),
                    ))
                    .returning(Notification::as_returning())
                    .get_result::<Notification>(conn)
                    .await
                    .optional()?;

                    if let Some(notification) = updated {
                        return Ok(notification);
                    }

                    // Already read: return the caller's row unchanged so the
                    // endpoint is idempotent. A foreign or missing id still
                    // matches nothing here and surfaces as NotFound.
                    table::table
                        .find(id)
                        .filter(table::user_id.eq(user_id))
                        .first::<Notification>(conn)
                        .await
                })
            })
            .await
    }
}

#[cfg(test)]
pub use crate::repositories::traits::notifications_trait::MockINotificationRepository;
