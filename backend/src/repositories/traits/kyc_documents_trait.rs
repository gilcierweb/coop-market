#![allow(dead_code)]

use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;

use crate::models::kyc_document::{KycDocument, NewKycDocument};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IKycDocumentRepository: Send + Sync {
    async fn all(&self) -> QueryResult<Vec<KycDocument>>;
    async fn find(&self, id: &Uuid) -> QueryResult<KycDocument>;
    async fn list_by_verification_id(
        &self,
        verification_id: &Uuid,
    ) -> QueryResult<Vec<KycDocument>>;
    async fn create(&self, item: &NewKycDocument) -> QueryResult<KycDocument>;
}
