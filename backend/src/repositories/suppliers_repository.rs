use diesel::QueryResult;
use diesel::{ExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::suppliers as table;
use crate::models::supplier::{NewSupplier, Supplier};
pub use crate::repositories::traits::suppliers_trait::ISupplierRepository;

pub struct SuppliersRepository {
    db: DBPool,
}

impl SuppliersRepository {
    pub fn new(pool: DBPool) -> Self {
        Self { db: pool }
    }
}

#[async_trait::async_trait]
impl ISupplierRepository for SuppliersRepository {
    async fn all(&self) -> QueryResult<Vec<Supplier>> {
        self.db
            .run(|conn| {
                Box::pin(async move {
                    table::table
                        .order(table::created_at.desc())
                        .load::<Supplier>(conn)
                        .await
                })
            })
            .await
    }

    async fn find(&self, id: &Uuid) -> QueryResult<Supplier> {
        let id = *id;
        self.db
            .run(move |conn| {
                Box::pin(async move { table::table.find(id).first::<Supplier>(conn).await })
            })
            .await
    }

    async fn create(&self, item: &NewSupplier) -> QueryResult<Supplier> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(table::table)
                        .values(&item)
                        .returning(Supplier::as_returning())
                        .get_result(conn)
                        .await
                })
            })
            .await
    }
}

#[cfg(test)]
pub use crate::repositories::traits::suppliers_trait::MockISupplierRepository;
