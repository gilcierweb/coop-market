use diesel::{ExpressionMethods, QueryDsl, QueryResult, SelectableHelper};
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::purchase_requests as table;
use crate::models::purchase_request::{NewPurchaseRequest, PurchaseRequest};
pub use crate::repositories::traits::purchase_requests_trait::IPurchaseRequestRepository;

pub struct PurchaseRequestsRepository {
    db: DBPool,
}

impl PurchaseRequestsRepository {
    pub fn new(pool: DBPool) -> Self {
        Self { db: pool }
    }
}

#[async_trait::async_trait]
impl IPurchaseRequestRepository for PurchaseRequestsRepository {
    async fn all(&self) -> QueryResult<Vec<PurchaseRequest>> {
        self.db
            .run(|conn| {
                Box::pin(async move {
                    table::table
                        .order(table::created_at.desc())
                        .load::<PurchaseRequest>(conn)
                        .await
                })
            })
            .await
    }

    async fn find(&self, id: &Uuid) -> QueryResult<PurchaseRequest> {
        let id = *id;
        self.db
            .run(move |conn| {
                Box::pin(async move { table::table.find(id).first::<PurchaseRequest>(conn).await })
            })
            .await
    }

    async fn create(&self, item: &NewPurchaseRequest) -> QueryResult<PurchaseRequest> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(table::table)
                        .values(&item)
                        .returning(PurchaseRequest::as_returning())
                        .get_result(conn)
                        .await
                })
            })
            .await
    }
}

#[cfg(test)]
pub use crate::repositories::traits::purchase_requests_trait::MockIPurchaseRequestRepository;
