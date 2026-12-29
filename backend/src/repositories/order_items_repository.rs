use diesel::QueryResult;
use diesel::{ExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::order_items as table;
use crate::models::order_item::{NewOrderItem, OrderItem};
pub use crate::repositories::traits::order_items_trait::IOrderItemRepository;

pub struct OrderItemsRepository {
    db: DBPool,
}

impl OrderItemsRepository {
    pub fn new(pool: DBPool) -> Self {
        Self { db: pool }
    }
}

#[async_trait::async_trait]
impl IOrderItemRepository for OrderItemsRepository {

    async fn all(&self) -> QueryResult<Vec<OrderItem>> {
        self.db
            .run(|conn| {
                Box::pin(async move {
                    table::table
                        .order(table::created_at.desc())
                        .load::<OrderItem>(conn)
                        .await
                })
            })
            .await
    }

    async fn list_by_order_id(&self, order_id: &Uuid) -> QueryResult<Vec<OrderItem>> {
        let order_id = *order_id;
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    table::table
                        .filter(table::order_id.eq(order_id))
                        .order(table::created_at.asc())
                        .load::<OrderItem>(conn)
                        .await
                })
            })
            .await
    }

    async fn create(&self, item: &NewOrderItem) -> QueryResult<OrderItem> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(table::table)
                        .values(&item)
                        .returning(OrderItem::as_returning())
                        .get_result(conn)
                        .await
                })
            })
            .await
    }
}

#[cfg(test)]
pub use crate::repositories::traits::order_items_trait::MockIOrderItemRepository;
