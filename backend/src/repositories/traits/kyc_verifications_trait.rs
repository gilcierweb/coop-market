#![allow(dead_code)]

use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;

use crate::models::kyc_verification::{KycVerification, NewKycVerification};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IKycVerificationRepository: Send + Sync {
    async fn all(&self) -> QueryResult<Vec<KycVerification>>;
    async fn find(&self, id: &Uuid) -> QueryResult<KycVerification>;
    async fn list_by_member_id(&self, member_id: &Uuid) -> QueryResult<Vec<KycVerification>>;
    async fn create(&self, item: &NewKycVerification) -> QueryResult<KycVerification>;
}
