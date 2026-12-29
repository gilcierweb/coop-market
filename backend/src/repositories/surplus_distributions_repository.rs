use diesel::QueryResult;
use diesel::{ExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::surplus_distributions as table;
use crate::models::surplus_distribution::{NewSurplusDistribution, SurplusDistribution};
pub use crate::repositories::traits::surplus_distributions_trait::ISurplusDistributionRepository;

pub struct SurplusDistributionsRepository {
    db: DBPool,
}

impl SurplusDistributionsRepository {
    pub fn new(pool: DBPool) -> Self {
        Self { db: pool }
    }
}

#[async_trait::async_trait]
impl ISurplusDistributionRepository for SurplusDistributionsRepository {

    async fn all(&self) -> QueryResult<Vec<SurplusDistribution>> {
        self.db
            .run(|conn| {
                Box::pin(async move {
                    table::table
                        .order(table::created_at.desc())
                        .load::<SurplusDistribution>(conn)
                        .await
                })
            })
            .await
    }

    async fn list_by_surplus_id(
        &self,
        surplus_id: &Uuid,
    ) -> QueryResult<Vec<SurplusDistribution>> {
        let surplus_id = *surplus_id;
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    table::table
                        .filter(table::surplus_id.eq(surplus_id))
                        .order(table::created_at.asc())
                        .load::<SurplusDistribution>(conn)
                        .await
                })
            })
            .await
    }

    async fn list_by_member_id(&self, member_id: &Uuid) -> QueryResult<Vec<SurplusDistribution>> {
        let member_id = *member_id;
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    table::table
                        .filter(table::member_id.eq(member_id))
                        .order(table::created_at.desc())
                        .load::<SurplusDistribution>(conn)
                        .await
                })
            })
            .await
    }

    async fn create(&self, item: &NewSurplusDistribution) -> QueryResult<SurplusDistribution> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(table::table)
                        .values(&item)
                        .returning(SurplusDistribution::as_returning())
                        .get_result(conn)
                        .await
                })
            })
            .await
    }
}

#[cfg(test)]
pub use crate::repositories::traits::surplus_distributions_trait::MockISurplusDistributionRepository;
