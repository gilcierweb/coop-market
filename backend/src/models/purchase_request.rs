use diesel::{Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use time::{OffsetDateTime};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::db::schema::purchase_requests;

crate::smallint_enum! {
    pub enum PurchaseRequestStatus {
        Draft = 1 => "draft",
        Quoting = 2 => "quoting",
        Awarded = 3 => "awarded",
        Received = 4 => "received",
        Cancelled = 5 => "cancelled",
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable, ToSchema)]
#[diesel(table_name = purchase_requests)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct PurchaseRequest {
    #[serde(default)]
    pub id: Uuid,
    pub created_by: Uuid,
    pub status: PurchaseRequestStatus,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub updated_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, ToSchema)]
#[diesel(table_name = purchase_requests)]
pub struct NewPurchaseRequest {
    pub created_by: Uuid,
    #[serde(default)]
    pub status: PurchaseRequestStatus,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_every_column_of_purchase_requests() {
        use diesel::prelude::*;
        let _select = purchase_requests::table.select(
            <PurchaseRequest as diesel::prelude::SelectableHelper<diesel::pg::Pg>>::as_select()
        );
    }

    #[test]
    fn status_discriminants_match_the_migration() {
        assert_eq!(PurchaseRequestStatus::Draft.as_i16(), 1);
        assert_eq!(PurchaseRequestStatus::Received.as_i16(), 4);
        assert_eq!(PurchaseRequestStatus::Cancelled.as_i16(), 5);
    }

}
