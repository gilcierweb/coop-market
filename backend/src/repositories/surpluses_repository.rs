use diesel::QueryResult;
use diesel::{ExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::surpluses as table;
use crate::models::surplus::{NewSurplus, Surplus};
pub use crate::repositories::traits::surpluses_trait::ISurplusRepository;

pub struct SurplusesRepository {
    db: DBPool,
}

impl SurplusesRepository {
    pub fn new(pool: DBPool) -> Self {
        Self { db: pool }
    }
}

#[async_trait::async_trait]
impl ISurplusRepository for SurplusesRepository {
    async fn all(&self) -> QueryResult<Vec<Surplus>> {
        self.db
            .run(|conn| {
                Box::pin(async move {
                    table::table
                        .order(table::created_at.desc())
                        .load::<Surplus>(conn)
                        .await
                })
            })
            .await
    }

    async fn find(&self, id: &Uuid) -> QueryResult<Surplus> {
        let id = *id;
        self.db
            .run(move |conn| {
                Box::pin(async move { table::table.find(id).first::<Surplus>(conn).await })
            })
            .await
    }

    async fn list_by_unit_id(&self, unit_id: &Uuid) -> QueryResult<Vec<Surplus>> {
        let unit_id = *unit_id;
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    table::table
                        .filter(table::unit_id.eq(unit_id))
                        .order(table::created_at.desc())
                        .load::<Surplus>(conn)
                        .await
                })
            })
            .await
    }

    async fn create(&self, item: &NewSurplus) -> QueryResult<Surplus> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(table::table)
                        .values(&item)
                        .returning(Surplus::as_returning())
                        .get_result(conn)
                        .await
                })
            })
            .await
    }
}

#[cfg(test)]
pub use crate::repositories::traits::surpluses_trait::MockISurplusRepository;
