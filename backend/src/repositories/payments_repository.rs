use diesel::QueryResult;
use diesel::{ExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::payments as table;
use crate::models::payment::{NewPayment, Payment};
pub use crate::repositories::traits::payments_trait::IPaymentRepository;

pub struct PaymentsRepository {
    db: DBPool,
}

impl PaymentsRepository {
    pub fn new(pool: DBPool) -> Self {
        Self { db: pool }
    }
}

#[async_trait::async_trait]
impl IPaymentRepository for PaymentsRepository {
    async fn all(&self) -> QueryResult<Vec<Payment>> {
        self.db
            .run(|conn| {
                Box::pin(async move {
                    table::table
                        .order(table::created_at.desc())
                        .load::<Payment>(conn)
                        .await
                })
            })
            .await
    }

    async fn find(&self, id: &Uuid) -> QueryResult<Payment> {
        let id = *id;
        self.db
            .run(move |conn| {
                Box::pin(async move { table::table.find(id).first::<Payment>(conn).await })
            })
            .await
    }

    async fn list_by_member_id(&self, member_id: &Uuid) -> QueryResult<Vec<Payment>> {
        let member_id = *member_id;
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    table::table
                        .filter(table::member_id.eq(member_id))
                        .order(table::created_at.desc())
                        .load::<Payment>(conn)
                        .await
                })
            })
            .await
    }

    async fn create(&self, item: &NewPayment) -> QueryResult<Payment> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(table::table)
                        .values(&item)
                        .returning(Payment::as_returning())
                        .get_result(conn)
                        .await
                })
            })
            .await
    }
}

#[cfg(test)]
pub use crate::repositories::traits::payments_trait::MockIPaymentRepository;
