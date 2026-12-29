#![allow(dead_code)]

use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;

use crate::models::oauth_identity::{NewOAuthIdentity, OAuthIdentity, OAuthProvider};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IOAuthIdentityRepository: Send + Sync {
    async fn all(&self) -> QueryResult<Vec<OAuthIdentity>>;
    async fn find(&self, id: &Uuid) -> QueryResult<OAuthIdentity>;
    async fn list_by_user_id(&self, user_id: &Uuid) -> QueryResult<Vec<OAuthIdentity>>;
    async fn find_by_provider_subject(
        &self,
        provider: &OAuthProvider,
        provider_user_id: &str,
    ) -> QueryResult<Option<OAuthIdentity>>;
    async fn create(&self, item: &NewOAuthIdentity) -> QueryResult<OAuthIdentity>;
}
