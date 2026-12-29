use diesel::QueryResult;
use diesel::{ExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::categories as table;
use crate::models::category::{Category, NewCategory};
pub use crate::repositories::traits::categories_trait::ICategoryRepository;

pub struct CategoriesRepository {
    db: DBPool,
}

impl CategoriesRepository {
    pub fn new(pool: DBPool) -> Self {
        Self { db: pool }
    }
}

#[async_trait::async_trait]
impl ICategoryRepository for CategoriesRepository {
    async fn all(&self) -> QueryResult<Vec<Category>> {
        self.db
            .run(|conn| {
                Box::pin(async move {
                    table::table
                        .order(table::name.asc())
                        .load::<Category>(conn)
                        .await
                })
            })
            .await
    }

    async fn find(&self, id: &Uuid) -> QueryResult<Category> {
        let id = *id;
        self.db
            .run(move |conn| {
                Box::pin(async move { table::table.find(id).first::<Category>(conn).await })
            })
            .await
    }

    async fn create(&self, item: &NewCategory) -> QueryResult<Category> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(table::table)
                        .values(&item)
                        .returning(Category::as_returning())
                        .get_result(conn)
                        .await
                })
            })
            .await
    }
}

#[cfg(test)]
pub use crate::repositories::traits::categories_trait::MockICategoryRepository;
