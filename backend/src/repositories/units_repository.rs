use diesel::QueryResult;
use diesel::{ExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::units as table;
use crate::models::unit::{NewUnit, Unit};
pub use crate::repositories::traits::units_trait::IUnitRepository;

pub struct UnitsRepository {
    db: DBPool,
}

impl UnitsRepository {
    pub fn new(pool: DBPool) -> Self {
        Self { db: pool }
    }
}

#[async_trait::async_trait]
impl IUnitRepository for UnitsRepository {
    async fn all(&self) -> QueryResult<Vec<Unit>> {
        self.db
            .run(|conn| {
                Box::pin(async move {
                    table::table
                        .order(table::created_at.desc())
                        .load::<Unit>(conn)
                        .await
                })
            })
            .await
    }

    async fn find(&self, id: &Uuid) -> QueryResult<Unit> {
        let id = *id;
        self.db
            .run(move |conn| {
                Box::pin(async move { table::table.find(id).first::<Unit>(conn).await })
            })
            .await
    }

    async fn create(&self, item: &NewUnit) -> QueryResult<Unit> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(table::table)
                        .values(&item)
                        .returning(Unit::as_returning())
                        .get_result(conn)
                        .await
                })
            })
            .await
    }
}

#[cfg(test)]
pub use crate::repositories::traits::units_trait::MockIUnitRepository;
