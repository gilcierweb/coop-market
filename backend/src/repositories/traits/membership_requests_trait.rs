#![allow(dead_code)]

use async_trait::async_trait;
use diesel::QueryResult;
use uuid::Uuid;

use crate::models::membership_request::{
    MembershipRequest, MembershipRequestStatus, NewMembershipRequest,
};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait IMembershipRequestRepository: Send + Sync {
    async fn all(&self) -> QueryResult<Vec<MembershipRequest>>;
    async fn find(&self, id: &Uuid) -> QueryResult<MembershipRequest>;
    async fn list_by_user_id(&self, user_id: &Uuid) -> QueryResult<Vec<MembershipRequest>>;
    async fn create(&self, item: &NewMembershipRequest) -> QueryResult<MembershipRequest>;
    /// Advances a request to a decided state, stamping the reviewer and time.
    /// The transition is guarded by `status = Pending` in the same statement,
    /// so two concurrent decisions cannot both win and a decided row is never
    /// rewritten; it returns `NotFound` when the row is not pending.
    async fn record_decision(
        &self,
        id: &Uuid,
        status: MembershipRequestStatus,
        reviewed_by: Uuid,
        rejection_reason: Option<String>,
    ) -> QueryResult<MembershipRequest>;
}
