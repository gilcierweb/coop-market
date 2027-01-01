use diesel::QueryResult;
use diesel::{ExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::membership_requests as table;
use crate::models::membership_request::{
    MembershipRequest, MembershipRequestStatus, NewMembershipRequest,
};
pub use crate::repositories::traits::membership_requests_trait::IMembershipRequestRepository;

pub struct MembershipRequestsRepository {
    db: DBPool,
}

impl MembershipRequestsRepository {
    pub fn new(pool: DBPool) -> Self {
        Self { db: pool }
    }
}

#[async_trait::async_trait]
impl IMembershipRequestRepository for MembershipRequestsRepository {
    async fn all(&self) -> QueryResult<Vec<MembershipRequest>> {
        self.db
            .run(|conn| {
                Box::pin(async move {
                    table::table
                        .order(table::created_at.desc())
                        .load::<MembershipRequest>(conn)
                        .await
                })
            })
            .await
    }

    async fn find(&self, id: &Uuid) -> QueryResult<MembershipRequest> {
        let id = *id;
        self.db
            .run(move |conn| {
                Box::pin(
                    async move { table::table.find(id).first::<MembershipRequest>(conn).await },
                )
            })
            .await
    }

    async fn list_by_user_id(&self, user_id: &Uuid) -> QueryResult<Vec<MembershipRequest>> {
        let user_id = *user_id;
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    table::table
                        .filter(table::user_id.eq(user_id))
                        .order(table::created_at.desc())
                        .load::<MembershipRequest>(conn)
                        .await
                })
            })
            .await
    }

    async fn create(&self, item: &NewMembershipRequest) -> QueryResult<MembershipRequest> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(table::table)
                        .values(&item)
                        .returning(MembershipRequest::as_returning())
                        .get_result(conn)
                        .await
                })
            })
            .await
    }

    async fn record_decision(
        &self,
        id: &Uuid,
        status: MembershipRequestStatus,
        reviewed_by: Uuid,
        rejection_reason: Option<String>,
    ) -> QueryResult<MembershipRequest> {
        let id = *id;
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    // The `status = Pending` guard lives in the UPDATE itself so
                    // the decision is atomic: a concurrent or repeat decision
                    // matches no row and surfaces as NotFound.
                    let now = OffsetDateTime::now_utc();
                    diesel::update(
                        table::table
                            .find(id)
                            .filter(table::status.eq(MembershipRequestStatus::Pending)),
                    )
                    .set((
                        table::status.eq(status),
                        table::reviewed_by.eq(reviewed_by),
                        table::reviewed_at.eq(Some(now)),
                        table::rejection_reason.eq(rejection_reason),
                        table::updated_at.eq(now),
                    ))
                    .returning(MembershipRequest::as_returning())
                    .get_result(conn)
                    .await
                })
            })
            .await
    }
}

#[cfg(test)]
pub use crate::repositories::traits::membership_requests_trait::MockIMembershipRequestRepository;
