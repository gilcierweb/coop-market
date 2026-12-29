use diesel::{QueryResult, ExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::financial_entries as table;
use crate::models::financial_entry::{FinancialEntry, NewFinancialEntry};
pub use crate::repositories::traits::financial_entries_trait::IFinancialEntryRepository;

pub struct FinancialEntriesRepository {
    db: DBPool,
}

impl FinancialEntriesRepository {
    pub fn new(pool: DBPool) -> Self {
        Self { db: pool }
    }
}

#[async_trait::async_trait]
impl IFinancialEntryRepository for FinancialEntriesRepository {

    async fn all(&self) -> QueryResult<Vec<FinancialEntry>> {
        self.db
            .run(|conn| {
                Box::pin(async move {
                    table::table
                        .order(table::created_at.desc())
                        .load::<FinancialEntry>(conn)
                        .await
                })
            })
            .await
    }

    async fn find(&self, id: &Uuid) -> QueryResult<FinancialEntry> {
        let id = *id;
        self.db
            .run(move |conn| {
                Box::pin(async move { table::table.find(id).first::<FinancialEntry>(conn).await })
            })
            .await
    }

    async fn list_by_member_id(&self, member_id: &Uuid) -> QueryResult<Vec<FinancialEntry>> {
        let member_id = *member_id;
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    table::table
                        .filter(table::member_id.eq(member_id))
                        .order(table::created_at.desc())
                        .load::<FinancialEntry>(conn)
                        .await
                })
            })
            .await
    }

    async fn create(&self, item: &NewFinancialEntry) -> QueryResult<FinancialEntry> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(table::table)
                        .values(&item)
                        .returning(FinancialEntry::as_returning())
                        .get_result(conn)
                        .await
                })
            })
            .await
    }
}

#[cfg(test)]
pub use crate::repositories::traits::financial_entries_trait::MockIFinancialEntryRepository;
