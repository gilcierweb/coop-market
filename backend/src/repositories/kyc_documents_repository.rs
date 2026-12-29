use diesel::{QueryResult, ExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::kyc_documents as table;
use crate::models::kyc_document::{KycDocument, NewKycDocument};
pub use crate::repositories::traits::kyc_documents_trait::IKycDocumentRepository;

pub struct KycDocumentsRepository {
    db: DBPool,
}

impl KycDocumentsRepository {
    pub fn new(pool: DBPool) -> Self {
        Self { db: pool }
    }
}

#[async_trait::async_trait]
impl IKycDocumentRepository for KycDocumentsRepository {

    async fn all(&self) -> QueryResult<Vec<KycDocument>> {
        self.db
            .run(|conn| {
                Box::pin(async move {
                    table::table
                        .order(table::created_at.desc())
                        .load::<KycDocument>(conn)
                        .await
                })
            })
            .await
    }

    async fn find(&self, id: &Uuid) -> QueryResult<KycDocument> {
        let id = *id;
        self.db
            .run(move |conn| {
                Box::pin(async move { table::table.find(id).first::<KycDocument>(conn).await })
            })
            .await
    }

    async fn list_by_verification_id(
        &self,
        verification_id: &Uuid,
    ) -> QueryResult<Vec<KycDocument>> {
        let verification_id = *verification_id;
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    table::table
                        .filter(table::verification_id.eq(verification_id))
                        .order(table::created_at.asc())
                        .load::<KycDocument>(conn)
                        .await
                })
            })
            .await
    }

    async fn create(&self, item: &NewKycDocument) -> QueryResult<KycDocument> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(table::table)
                        .values(&item)
                        .returning(KycDocument::as_returning())
                        .get_result(conn)
                        .await
                })
            })
            .await
    }
}

#[cfg(test)]
pub use crate::repositories::traits::kyc_documents_trait::MockIKycDocumentRepository;
