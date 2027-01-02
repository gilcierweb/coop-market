use diesel::{Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use time::{Date, OffsetDateTime};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::db::schema::members;

crate::smallint_enum! {
    pub enum MemberStatus {
        Pending = 1 => "pending",
        Active = 2 => "active",
        Delinquent = 3 => "delinquent",
        Suspended = 4 => "suspended",
        Terminated = 5 => "terminated",
    }
}

impl NewMember {
    /// A pending member has not joined yet; every other status requires a
    /// join date. The database holds no enum CHECK, so the model owns it.
    pub fn is_consistent(&self) -> bool {
        (self.status == MemberStatus::Pending) == self.joined_at.is_none()
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable, ToSchema)]
#[diesel(table_name = members)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Member {
    #[serde(default)]
    pub id: Uuid,
    pub user_id: Uuid,
    pub unit_id: Uuid,
    pub membership_number: String,
    pub status: MemberStatus,
    #[serde(with = "crate::utils::wire_time::date_option")]
    pub joined_at: Option<Date>,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub updated_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, ToSchema)]
#[diesel(table_name = members)]
pub struct NewMember {
    pub user_id: Uuid,
    pub unit_id: Uuid,
    pub membership_number: String,
    #[serde(default)]
    pub status: MemberStatus,
    pub joined_at: Option<Date>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_every_column_of_members() {
        use diesel::prelude::*;
        let _select = members::table.select(<Member as diesel::prelude::SelectableHelper<
            diesel::pg::Pg,
        >>::as_select());
    }

    fn sample() -> NewMember {
        NewMember {
            user_id: Uuid::new_v4(),
            unit_id: Uuid::new_v4(),
            membership_number: "001".to_string(),
            status: MemberStatus::Pending,
            joined_at: None,
        }
    }

    #[test]
    fn pending_member_without_joined_at_is_consistent() {
        assert!(sample().is_consistent());
    }

    #[test]
    fn active_member_requires_joined_at() {
        let mut member = sample();
        member.status = MemberStatus::Active;
        assert!(!member.is_consistent());
        member.joined_at = Some(time::macros::date!(2026 - 01 - 15));
        assert!(member.is_consistent());
    }

    #[test]
    fn active_member_without_joined_at_is_rejected_but_pending_with_date_is_too() {
        let mut member = sample();
        member.joined_at = Some(time::macros::date!(2026 - 01 - 15));
        assert!(!member.is_consistent());
        member.status = MemberStatus::Active;
        assert!(member.is_consistent());
    }

    #[test]
    fn status_discriminants_match_the_migration() {
        assert_eq!(MemberStatus::Pending.as_i16(), 1);
        assert_eq!(MemberStatus::Active.as_i16(), 2);
        assert_eq!(MemberStatus::Delinquent.as_i16(), 3);
        assert_eq!(MemberStatus::Suspended.as_i16(), 4);
        assert_eq!(MemberStatus::Terminated.as_i16(), 5);
    }
}
