use diesel::{Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use time::{OffsetDateTime};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::db::schema::kyc_verifications;

crate::smallint_enum! {
    pub enum KycStatus {
        Pending = 1 => "pending",
        Approved = 2 => "approved",
        Rejected = 3 => "rejected",
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable, ToSchema)]
#[diesel(table_name = kyc_verifications)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct KycVerification {
    #[serde(default)]
    pub id: Uuid,
    pub member_id: Uuid,
    pub status: KycStatus,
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
#[diesel(table_name = kyc_verifications)]
pub struct NewKycVerification {
    pub member_id: Uuid,
    #[serde(default)]
    pub status: KycStatus,
    pub reviewed_by: Option<Uuid>,
    #[serde(with = "crate::utils::wire_time::option")]
    pub reviewed_at: Option<OffsetDateTime>,
    pub rejection_reason: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_every_column_of_kyc_verifications() {
        use diesel::prelude::*;
        let _select = kyc_verifications::table.select(
            <KycVerification as diesel::prelude::SelectableHelper<diesel::pg::Pg>>::as_select()
        );
    }

    #[test]
    fn status_discriminants_match_the_migration() {
        assert_eq!(KycStatus::Pending.as_i16(), 1);
        assert_eq!(KycStatus::Approved.as_i16(), 2);
        assert_eq!(KycStatus::Rejected.as_i16(), 3);
    }

}
