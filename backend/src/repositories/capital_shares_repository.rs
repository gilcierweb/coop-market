use diesel::QueryResult;
use diesel::{ExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::capital_shares as table;
use crate::models::capital_share::{CapitalShare, NewCapitalShare};
pub use crate::repositories::traits::capital_shares_trait::ICapitalShareRepository;

pub struct CapitalSharesRepository {
    db: DBPool,
}

impl CapitalSharesRepository {
    pub fn new(pool: DBPool) -> Self {
        Self { db: pool }
    }
}

#[async_trait::async_trait]
impl ICapitalShareRepository for CapitalSharesRepository {

    async fn all(&self) -> QueryResult<Vec<CapitalShare>> {
        self.db
            .run(|conn| {
                Box::pin(async move {
                    table::table
                        .order(table::created_at.desc())
                        .load::<CapitalShare>(conn)
                        .await
                })
            })
            .await
    }

    async fn find(&self, id: &Uuid) -> QueryResult<CapitalShare> {
        let id = *id;
        self.db
            .run(move |conn| {
                Box::pin(async move { table::table.find(id).first::<CapitalShare>(conn).await })
            })
            .await
    }

    async fn list_by_member_id(&self, member_id: &Uuid) -> QueryResult<Vec<CapitalShare>> {
        let member_id = *member_id;
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    table::table
                        .filter(table::member_id.eq(member_id))
                        .order(table::created_at.desc())
                        .load::<CapitalShare>(conn)
                        .await
                })
            })
            .await
    }

    async fn create(&self, item: &NewCapitalShare) -> QueryResult<CapitalShare> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(table::table)
                        .values(&item)
                        .returning(CapitalShare::as_returning())
                        .get_result(conn)
                        .await
                })
            })
            .await
    }
}

#[cfg(test)]
pub use crate::repositories::traits::capital_shares_trait::MockICapitalShareRepository;
