use diesel::QueryResult;
use diesel::{ExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::kyc_verifications as table;
use crate::models::kyc_verification::{KycVerification, NewKycVerification};
pub use crate::repositories::traits::kyc_verifications_trait::IKycVerificationRepository;

pub struct KycVerificationsRepository {
    db: DBPool,
}

impl KycVerificationsRepository {
    pub fn new(pool: DBPool) -> Self {
        Self { db: pool }
    }
}

#[async_trait::async_trait]
impl IKycVerificationRepository for KycVerificationsRepository {

    async fn all(&self) -> QueryResult<Vec<KycVerification>> {
        self.db
            .run(|conn| {
                Box::pin(async move {
                    table::table
                        .order(table::created_at.desc())
                        .load::<KycVerification>(conn)
                        .await
                })
            })
            .await
    }

    async fn find(&self, id: &Uuid) -> QueryResult<KycVerification> {
        let id = *id;
        self.db
            .run(move |conn| {
                Box::pin(async move { table::table.find(id).first::<KycVerification>(conn).await })
            })
            .await
    }

    async fn list_by_member_id(&self, member_id: &Uuid) -> QueryResult<Vec<KycVerification>> {
        let member_id = *member_id;
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    table::table
                        .filter(table::member_id.eq(member_id))
                        .order(table::created_at.desc())
                        .load::<KycVerification>(conn)
                        .await
                })
            })
            .await
    }

    async fn create(&self, item: &NewKycVerification) -> QueryResult<KycVerification> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(table::table)
                        .values(&item)
                        .returning(KycVerification::as_returning())
                        .get_result(conn)
                        .await
                })
            })
            .await
    }
}

#[cfg(test)]
pub use crate::repositories::traits::kyc_verifications_trait::MockIKycVerificationRepository;
