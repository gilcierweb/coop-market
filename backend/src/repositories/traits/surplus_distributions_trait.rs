#![allow(dead_code)]

use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;

use crate::models::surplus_distribution::{NewSurplusDistribution, SurplusDistribution};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait ISurplusDistributionRepository: Send + Sync {
    async fn all(&self) -> QueryResult<Vec<SurplusDistribution>>;
    async fn list_by_surplus_id(&self, surplus_id: &Uuid) -> QueryResult<Vec<SurplusDistribution>>;
    async fn list_by_member_id(&self, member_id: &Uuid) -> QueryResult<Vec<SurplusDistribution>>;
    async fn create(&self, item: &NewSurplusDistribution) -> QueryResult<SurplusDistribution>;
}
