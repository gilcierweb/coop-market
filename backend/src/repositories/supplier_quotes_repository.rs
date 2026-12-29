use diesel::QueryResult;
use diesel::{ExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::supplier_quotes as table;
use crate::models::supplier_quote::{NewSupplierQuote, SupplierQuote};
pub use crate::repositories::traits::supplier_quotes_trait::ISupplierQuoteRepository;

pub struct SupplierQuotesRepository {
    db: DBPool,
}

impl SupplierQuotesRepository {
    pub fn new(pool: DBPool) -> Self {
        Self { db: pool }
    }
}

#[async_trait::async_trait]
impl ISupplierQuoteRepository for SupplierQuotesRepository {

    async fn all(&self) -> QueryResult<Vec<SupplierQuote>> {
        self.db
            .run(|conn| {
                Box::pin(async move {
                    table::table
                        .order(table::created_at.desc())
                        .load::<SupplierQuote>(conn)
                        .await
                })
            })
            .await
    }

    async fn find(&self, id: &Uuid) -> QueryResult<SupplierQuote> {
        let id = *id;
        self.db
            .run(move |conn| {
                Box::pin(async move { table::table.find(id).first::<SupplierQuote>(conn).await })
            })
            .await
    }

    async fn list_by_purchase_request_id(
        &self,
        purchase_request_id: &Uuid,
    ) -> QueryResult<Vec<SupplierQuote>> {
        let purchase_request_id = *purchase_request_id;
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    table::table
                        .filter(table::purchase_request_id.eq(purchase_request_id))
                        .order(table::created_at.desc())
                        .load::<SupplierQuote>(conn)
                        .await
                })
            })
            .await
    }

    async fn create(&self, item: &NewSupplierQuote) -> QueryResult<SupplierQuote> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(table::table)
                        .values(&item)
                        .returning(SupplierQuote::as_returning())
                        .get_result(conn)
                        .await
                })
            })
            .await
    }
}

#[cfg(test)]
pub use crate::repositories::traits::supplier_quotes_trait::MockISupplierQuoteRepository;
