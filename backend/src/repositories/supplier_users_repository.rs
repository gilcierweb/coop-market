use diesel::QueryResult;
use diesel::{ExpressionMethods, OptionalExtension, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::supplier_users as table;
use crate::models::supplier_user::{NewSupplierUser, SupplierUser};
pub use crate::repositories::traits::supplier_users_trait::ISupplierUserRepository;

pub struct SupplierUsersRepository {
    db: DBPool,
}

impl SupplierUsersRepository {
    pub fn new(pool: DBPool) -> Self {
        Self { db: pool }
    }
}

#[async_trait::async_trait]
impl ISupplierUserRepository for SupplierUsersRepository {

    async fn all(&self) -> QueryResult<Vec<SupplierUser>> {
        self.db
            .run(|conn| {
                Box::pin(async move {
                    table::table
                        .order(table::created_at.desc())
                        .load::<SupplierUser>(conn)
                        .await
                })
            })
            .await
    }

    async fn find(&self, id: &Uuid) -> QueryResult<SupplierUser> {
        let id = *id;
        self.db
            .run(move |conn| {
                Box::pin(async move { table::table.find(id).first::<SupplierUser>(conn).await })
            })
            .await
    }

    async fn find_by_user_id(&self, user_id: &Uuid) -> QueryResult<Option<SupplierUser>> {
        let user_id = *user_id;
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    table::table
                        .filter(table::user_id.eq(user_id))
                        .select(SupplierUser::as_select())
                        .first::<SupplierUser>(conn)
                        .await
                        .optional()
                })
            })
            .await
    }

    async fn create(&self, item: &NewSupplierUser) -> QueryResult<SupplierUser> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(table::table)
                        .values(&item)
                        .returning(SupplierUser::as_returning())
                        .get_result(conn)
                        .await
                })
            })
            .await
    }
}

#[cfg(test)]
pub use crate::repositories::traits::supplier_users_trait::MockISupplierUserRepository;
