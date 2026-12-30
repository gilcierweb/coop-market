use diesel::QueryResult;
use diesel::{ExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::products as table;
use crate::models::product::{NewProduct, Product};
pub use crate::repositories::traits::products_trait::IProductRepository;

pub struct ProductsRepository {
    db: DBPool,
}

impl ProductsRepository {
    pub fn new(pool: DBPool) -> Self {
        Self { db: pool }
    }
}

#[async_trait::async_trait]
impl IProductRepository for ProductsRepository {
    async fn all(&self) -> QueryResult<Vec<Product>> {
        self.db
            .run(|conn| {
                Box::pin(async move {
                    table::table
                        .order(table::created_at.desc())
                        .load::<Product>(conn)
                        .await
                })
            })
            .await
    }

    async fn find(&self, id: &Uuid) -> QueryResult<Product> {
        let id = *id;
        self.db
            .run(move |conn| {
                Box::pin(async move { table::table.find(id).first::<Product>(conn).await })
            })
            .await
    }

    async fn list_by_unit_id(&self, unit_id: &Uuid) -> QueryResult<Vec<Product>> {
        let unit_id = *unit_id;
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    table::table
                        .filter(table::unit_id.eq(unit_id))
                        .order(table::name.asc())
                        .load::<Product>(conn)
                        .await
                })
            })
            .await
    }

    async fn create(&self, item: &NewProduct) -> QueryResult<Product> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(table::table)
                        .values(&item)
                        .returning(Product::as_returning())
                        .get_result(conn)
                        .await
                })
            })
            .await
    }
}

#[cfg(test)]
pub use crate::repositories::traits::products_trait::MockIProductRepository;
