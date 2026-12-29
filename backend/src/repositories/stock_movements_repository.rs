use diesel::QueryResult;
use diesel::{ExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::stock_movements as table;
use crate::models::stock_movement::{NewStockMovement, StockMovement};
pub use crate::repositories::traits::stock_movements_trait::IStockMovementRepository;

pub struct StockMovementsRepository {
    db: DBPool,
}

impl StockMovementsRepository {
    pub fn new(pool: DBPool) -> Self {
        Self { db: pool }
    }
}

#[async_trait::async_trait]
impl IStockMovementRepository for StockMovementsRepository {

    async fn all(&self) -> QueryResult<Vec<StockMovement>> {
        self.db
            .run(|conn| {
                Box::pin(async move {
                    table::table
                        .order(table::created_at.desc())
                        .load::<StockMovement>(conn)
                        .await
                })
            })
            .await
    }

    async fn list_by_product_id(&self, product_id: &Uuid) -> QueryResult<Vec<StockMovement>> {
        let product_id = *product_id;
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    table::table
                        .filter(table::product_id.eq(product_id))
                        .order(table::created_at.desc())
                        .load::<StockMovement>(conn)
                        .await
                })
            })
            .await
    }

    async fn create(&self, item: &NewStockMovement) -> QueryResult<StockMovement> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(table::table)
                        .values(&item)
                        .returning(StockMovement::as_returning())
                        .get_result(conn)
                        .await
                })
            })
            .await
    }
}

#[cfg(test)]
pub use crate::repositories::traits::stock_movements_trait::MockIStockMovementRepository;
