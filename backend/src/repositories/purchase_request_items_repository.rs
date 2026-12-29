use diesel::QueryResult;
use diesel::{ExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::purchase_request_items as table;
use crate::models::purchase_request_item::{NewPurchaseRequestItem, PurchaseRequestItem};
pub use crate::repositories::traits::purchase_request_items_trait::IPurchaseRequestItemRepository;

pub struct PurchaseRequestItemsRepository {
    db: DBPool,
}

impl PurchaseRequestItemsRepository {
    pub fn new(pool: DBPool) -> Self {
        Self { db: pool }
    }
}

#[async_trait::async_trait]
impl IPurchaseRequestItemRepository for PurchaseRequestItemsRepository {

    async fn all(&self) -> QueryResult<Vec<PurchaseRequestItem>> {
        self.db
            .run(|conn| {
                Box::pin(async move {
                    table::table
                        .order(table::id.desc())
                        .load::<PurchaseRequestItem>(conn)
                        .await
                })
            })
            .await
    }

    async fn list_by_purchase_request_id(
        &self,
        purchase_request_id: &Uuid,
    ) -> QueryResult<Vec<PurchaseRequestItem>> {
        let purchase_request_id = *purchase_request_id;
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    table::table
                        .filter(table::purchase_request_id.eq(purchase_request_id))
                        .load::<PurchaseRequestItem>(conn)
                        .await
                })
            })
            .await
    }

    async fn create(&self, item: &NewPurchaseRequestItem) -> QueryResult<PurchaseRequestItem> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(table::table)
                        .values(&item)
                        .returning(PurchaseRequestItem::as_returning())
                        .get_result(conn)
                        .await
                })
            })
            .await
    }
}

#[cfg(test)]
pub use crate::repositories::traits::purchase_request_items_trait::MockIPurchaseRequestItemRepository;
