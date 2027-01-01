use diesel::{Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::db::schema::membership_requests;

crate::smallint_enum! {
    pub enum MembershipRequestStatus {
        Pending = 1 => "pending",
        Approved = 2 => "approved",
        Rejected = 3 => "rejected",
    }
}

/// A candidate's application to join a cooperative unit. The administration
/// decides it (approve/reject); approval does not create the member record
/// here, that stays in the existing members flow.
#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable, ToSchema)]
#[diesel(table_name = membership_requests)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct MembershipRequest {
    #[serde(default)]
    pub id: Uuid,
    pub user_id: Uuid,
    pub unit_id: Uuid,
    pub full_name: String,
    pub phone: Option<String>,
    pub message: Option<String>,
    pub status: MembershipRequestStatus,
    pub reviewed_by: Option<Uuid>,
    #[serde(with = "crate::utils::wire_time::option")]
    pub reviewed_at: Option<OffsetDateTime>,
    pub rejection_reason: Option<String>,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub updated_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, ToSchema)]
#[diesel(table_name = membership_requests)]
pub struct NewMembershipRequest {
    pub user_id: Uuid,
    pub unit_id: Uuid,
    pub full_name: String,
    pub phone: Option<String>,
    pub message: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_every_column_of_membership_requests() {
        use diesel::prelude::*;
        let _select =
            membership_requests::table
                .select(<MembershipRequest as diesel::prelude::SelectableHelper<
                    diesel::pg::Pg,
                >>::as_select());
    }

    #[test]
    fn status_discriminants_match_the_migration() {
        assert_eq!(MembershipRequestStatus::Pending.as_i16(), 1);
        assert_eq!(MembershipRequestStatus::Approved.as_i16(), 2);
        assert_eq!(MembershipRequestStatus::Rejected.as_i16(), 3);
        assert_eq!(
            MembershipRequestStatus::parse("pending"),
            Some(MembershipRequestStatus::Pending)
        );
        assert_eq!(
            MembershipRequestStatus::parse("rejected"),
            Some(MembershipRequestStatus::Rejected)
        );
    }
}
