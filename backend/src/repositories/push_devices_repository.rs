use diesel::QueryResult;
use diesel::{ExpressionMethods, OptionalExtension, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::push_devices as table;
use crate::models::push_device::{NewPushDevice, PushDevice};
pub use crate::repositories::traits::push_devices_trait::IPushDeviceRepository;

pub struct PushDevicesRepository {
    db: DBPool,
}

impl PushDevicesRepository {
    pub fn new(pool: DBPool) -> Self {
        Self { db: pool }
    }
}

#[async_trait::async_trait]
impl IPushDeviceRepository for PushDevicesRepository {

    async fn all(&self) -> QueryResult<Vec<PushDevice>> {
        self.db
            .run(|conn| {
                Box::pin(async move {
                    table::table
                        .order(table::created_at.desc())
                        .load::<PushDevice>(conn)
                        .await
                })
            })
            .await
    }

    async fn find(&self, id: &Uuid) -> QueryResult<PushDevice> {
        let id = *id;
        self.db
            .run(move |conn| {
                Box::pin(async move { table::table.find(id).first::<PushDevice>(conn).await })
            })
            .await
    }

    async fn list_by_user_id(&self, user_id: &Uuid) -> QueryResult<Vec<PushDevice>> {
        let user_id = *user_id;
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    table::table
                        .filter(table::user_id.eq(user_id))
                        .order(table::created_at.desc())
                        .load::<PushDevice>(conn)
                        .await
                })
            })
            .await
    }

    async fn find_by_push_token(&self, push_token: &str) -> QueryResult<Option<PushDevice>> {
        let push_token = push_token.to_string();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    table::table
                        .filter(table::push_token.eq(push_token))
                        .select(PushDevice::as_select())
                        .first::<PushDevice>(conn)
                        .await
                        .optional()
                })
            })
            .await
    }

    async fn create(&self, item: &NewPushDevice) -> QueryResult<PushDevice> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(table::table)
                        .values(&item)
                        .returning(PushDevice::as_returning())
                        .get_result(conn)
                        .await
                })
            })
            .await
    }
}

#[cfg(test)]
pub use crate::repositories::traits::push_devices_trait::MockIPushDeviceRepository;
