use diesel::QueryResult;
use diesel::{ExpressionMethods, OptionalExtension, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::credit_ledgers as table;
use crate::models::credit_ledger::{CreditLedger, NewCreditLedger};
pub use crate::repositories::traits::credit_ledgers_trait::ICreditLedgerRepository;

pub struct CreditLedgersRepository {
    db: DBPool,
}

impl CreditLedgersRepository {
    pub fn new(pool: DBPool) -> Self {
        Self { db: pool }
    }
}

#[async_trait::async_trait]
impl ICreditLedgerRepository for CreditLedgersRepository {

    async fn all(&self) -> QueryResult<Vec<CreditLedger>> {
        self.db
            .run(|conn| {
                Box::pin(async move {
                    table::table
                        .order(table::created_at.desc())
                        .load::<CreditLedger>(conn)
                        .await
                })
            })
            .await
    }

    async fn find(&self, id: &Uuid) -> QueryResult<CreditLedger> {
        let id = *id;
        self.db
            .run(move |conn| {
                Box::pin(async move { table::table.find(id).first::<CreditLedger>(conn).await })
            })
            .await
    }

    async fn find_by_member_id(&self, member_id: &Uuid) -> QueryResult<Option<CreditLedger>> {
        let member_id = *member_id;
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    table::table
                        .filter(table::member_id.eq(member_id))
                        .select(CreditLedger::as_select())
                        .first::<CreditLedger>(conn)
                        .await
                        .optional()
                })
            })
            .await
    }

    async fn create(&self, item: &NewCreditLedger) -> QueryResult<CreditLedger> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(table::table)
                        .values(&item)
                        .returning(CreditLedger::as_returning())
                        .get_result(conn)
                        .await
                })
            })
            .await
    }
}

#[cfg(test)]
pub use crate::repositories::traits::credit_ledgers_trait::MockICreditLedgerRepository;
