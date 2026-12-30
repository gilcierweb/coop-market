use diesel::{Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::db::schema::capital_shares;

crate::smallint_enum! {
    pub enum CapitalSharePaymentStatus {
        Pending = 1 => "pending",
        Paid = 2 => "paid",
        Cancelled = 3 => "cancelled",
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable, ToSchema)]
#[diesel(table_name = capital_shares)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct CapitalShare {
    #[serde(default)]
    pub id: Uuid,
    pub member_id: Uuid,
    pub amount_cents: i64,
    pub payment_status: CapitalSharePaymentStatus,
    #[serde(with = "crate::utils::wire_time::option")]
    pub paid_at: Option<OffsetDateTime>,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub updated_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, ToSchema)]
#[diesel(table_name = capital_shares)]
pub struct NewCapitalShare {
    pub member_id: Uuid,
    pub amount_cents: i64,
    #[serde(default)]
    pub payment_status: CapitalSharePaymentStatus,
    #[serde(with = "crate::utils::wire_time::option")]
    pub paid_at: Option<OffsetDateTime>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_every_column_of_capital_shares() {
        use diesel::prelude::*;
        let _select =
            capital_shares::table.select(<CapitalShare as diesel::prelude::SelectableHelper<
                diesel::pg::Pg,
            >>::as_select());
    }

    #[test]
    fn payment_status_discriminants_match_the_migration() {
        assert_eq!(CapitalSharePaymentStatus::Pending.as_i16(), 1);
        assert_eq!(CapitalSharePaymentStatus::Paid.as_i16(), 2);
        assert_eq!(CapitalSharePaymentStatus::Cancelled.as_i16(), 3);
        assert_eq!(
            CapitalSharePaymentStatus::from_i16(2),
            Some(CapitalSharePaymentStatus::Paid)
        );
    }
}
