use diesel::{QueryResult, ExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::supplier_quote_items as table;
use crate::models::supplier_quote_item::{NewSupplierQuoteItem, SupplierQuoteItem};
pub use crate::repositories::traits::supplier_quote_items_trait::ISupplierQuoteItemRepository;

pub struct SupplierQuoteItemsRepository {
    db: DBPool,
}

impl SupplierQuoteItemsRepository {
    pub fn new(pool: DBPool) -> Self {
        Self { db: pool }
    }
}

#[async_trait::async_trait]
impl ISupplierQuoteItemRepository for SupplierQuoteItemsRepository {

    async fn all(&self) -> QueryResult<Vec<SupplierQuoteItem>> {
        self.db
            .run(|conn| {
                Box::pin(async move {
                    table::table
                        .order(table::id.desc())
                        .load::<SupplierQuoteItem>(conn)
                        .await
                })
            })
            .await
    }

    async fn list_by_quote_id(&self, quote_id: &Uuid) -> QueryResult<Vec<SupplierQuoteItem>> {
        let quote_id = *quote_id;
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    table::table
                        .filter(table::quote_id.eq(quote_id))
                        .load::<SupplierQuoteItem>(conn)
                        .await
                })
            })
            .await
    }

    async fn create(&self, item: &NewSupplierQuoteItem) -> QueryResult<SupplierQuoteItem> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(table::table)
                        .values(&item)
                        .returning(SupplierQuoteItem::as_returning())
                        .get_result(conn)
                        .await
                })
            })
            .await
    }
}

#[cfg(test)]
pub use crate::repositories::traits::supplier_quote_items_trait::MockISupplierQuoteItemRepository;
