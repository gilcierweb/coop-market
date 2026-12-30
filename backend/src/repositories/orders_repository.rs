use diesel::QueryResult;
use diesel::{ExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::orders as table;
use crate::models::order::{NewOrder, Order};
pub use crate::repositories::traits::orders_trait::IOrderRepository;

pub struct OrdersRepository {
    db: DBPool,
}

impl OrdersRepository {
    pub fn new(pool: DBPool) -> Self {
        Self { db: pool }
    }
}

#[async_trait::async_trait]
impl IOrderRepository for OrdersRepository {
    async fn all(&self) -> QueryResult<Vec<Order>> {
        self.db
            .run(|conn| {
                Box::pin(async move {
                    table::table
                        .order(table::created_at.desc())
                        .load::<Order>(conn)
                        .await
                })
            })
            .await
    }

    async fn find(&self, id: &Uuid) -> QueryResult<Order> {
        let id = *id;
        self.db
            .run(move |conn| {
                Box::pin(async move { table::table.find(id).first::<Order>(conn).await })
            })
            .await
    }

    async fn list_by_member_id(&self, member_id: &Uuid) -> QueryResult<Vec<Order>> {
        let member_id = *member_id;
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    table::table
                        .filter(table::member_id.eq(member_id))
                        .order(table::created_at.desc())
                        .load::<Order>(conn)
                        .await
                })
            })
            .await
    }

    async fn create(&self, item: &NewOrder) -> QueryResult<Order> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(table::table)
                        .values(&item)
                        .returning(Order::as_returning())
                        .get_result(conn)
                        .await
                })
            })
            .await
    }
}

#[cfg(test)]
pub use crate::repositories::traits::orders_trait::MockIOrderRepository;
