use diesel::{Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::db::schema::credit_ledgers;

impl CreditLedger {
    /// The balance may go negative up to the granted mutual credit limit.
    pub fn within_limit(&self) -> bool {
        self.balance_cents >= -self.credit_limit_cents
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable, ToSchema)]
#[diesel(table_name = credit_ledgers)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct CreditLedger {
    #[serde(default)]
    pub id: Uuid,
    pub member_id: Uuid,
    pub credit_limit_cents: i64,
    pub balance_cents: i64,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub updated_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, ToSchema)]
#[diesel(table_name = credit_ledgers)]
pub struct NewCreditLedger {
    pub member_id: Uuid,
    #[serde(default)]
    pub credit_limit_cents: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_every_column_of_credit_ledgers() {
        use diesel::prelude::*;
        let _select =
            credit_ledgers::table.select(<CreditLedger as diesel::prelude::SelectableHelper<
                diesel::pg::Pg,
            >>::as_select());
    }

    fn ledger(limit: i64, balance: i64) -> CreditLedger {
        CreditLedger {
            id: Uuid::new_v4(),
            member_id: Uuid::new_v4(),
            credit_limit_cents: limit,
            balance_cents: balance,
            created_at: OffsetDateTime::now_utc(),
            updated_at: OffsetDateTime::now_utc(),
        }
    }

    #[test]
    fn balance_at_the_credit_limit_is_allowed() {
        assert!(ledger(5000, -5000).within_limit());
        assert!(ledger(0, 0).within_limit());
    }

    #[test]
    fn balance_beyond_the_credit_limit_is_rejected() {
        assert!(!ledger(5000, -5001).within_limit());
        assert!(!ledger(0, -1).within_limit());
    }
}
