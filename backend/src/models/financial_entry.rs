use diesel::{Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use time::{OffsetDateTime};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::db::schema::financial_entries;

crate::smallint_enum! {
    pub enum FinancialEntryType {
        PurchaseDebit = 1 => "purchase_debit",
        PaymentCredit = 2 => "payment_credit",
        Reversal = 3 => "reversal",
        AdjustmentCredit = 4 => "adjustment_credit",
        AdjustmentDebit = 5 => "adjustment_debit",
        SurplusCredit = 6 => "surplus_credit",
    }
}

impl NewFinancialEntry {
    /// A reversal references exactly one original entry; every other type
    /// references none. The database holds no enum CHECK, so the model owns it.
    pub fn is_consistent(&self) -> bool {
        (self.entry_type == FinancialEntryType::Reversal) == self.reverses_entry_id.is_some()
    }
}

impl FinancialEntry {
    /// Signed change to `credit_ledgers.balance_cents`. A reversal applies the
    /// opposite sign of the entry it references; returns `None` when the
    /// original type is missing or itself a reversal.
    pub fn balance_delta_cents(
        &self,
        original_type: Option<FinancialEntryType>,
    ) -> Option<i64> {
        match self.entry_type {
            FinancialEntryType::PurchaseDebit | FinancialEntryType::AdjustmentDebit => {
                Some(-self.amount_cents)
            }
            FinancialEntryType::PaymentCredit
            | FinancialEntryType::AdjustmentCredit
            | FinancialEntryType::SurplusCredit => Some(self.amount_cents),
            FinancialEntryType::Reversal => match original_type {
                Some(FinancialEntryType::PurchaseDebit | FinancialEntryType::AdjustmentDebit) => {
                    Some(self.amount_cents)
                }
                Some(
                    FinancialEntryType::PaymentCredit
                    | FinancialEntryType::AdjustmentCredit
                    | FinancialEntryType::SurplusCredit,
                ) => Some(-self.amount_cents),
                Some(FinancialEntryType::Reversal) | None => None,
            },
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable, ToSchema)]
#[diesel(table_name = financial_entries)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct FinancialEntry {
    #[serde(default)]
    pub id: Uuid,
    pub member_id: Uuid,
    pub order_id: Option<Uuid>,
    pub payment_id: Option<Uuid>,
    pub surplus_id: Option<Uuid>,
    pub reverses_entry_id: Option<Uuid>,
    pub entry_type: FinancialEntryType,
    pub amount_cents: i64,
    pub reference_note: Option<String>,
    pub created_by: Uuid,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, ToSchema)]
#[diesel(table_name = financial_entries)]
pub struct NewFinancialEntry {
    pub member_id: Uuid,
    pub order_id: Option<Uuid>,
    pub payment_id: Option<Uuid>,
    pub surplus_id: Option<Uuid>,
    pub reverses_entry_id: Option<Uuid>,
    pub entry_type: FinancialEntryType,
    pub amount_cents: i64,
    pub reference_note: Option<String>,
    pub created_by: Uuid,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_every_column_of_financial_entries() {
        use diesel::prelude::*;
        let _select = financial_entries::table.select(
            <FinancialEntry as diesel::prelude::SelectableHelper<diesel::pg::Pg>>::as_select()
        );
    }

    fn sample() -> NewFinancialEntry {
        NewFinancialEntry {
            member_id: Uuid::new_v4(),
            order_id: None,
            payment_id: None,
            surplus_id: None,
            reverses_entry_id: None,
            entry_type: FinancialEntryType::PurchaseDebit,
            amount_cents: 2000,
            reference_note: None,
            created_by: Uuid::new_v4(),
        }
    }

    #[test]
    fn only_reversals_reference_an_original_entry() {
        let mut entry = sample();
        assert!(entry.is_consistent());
        entry.reverses_entry_id = Some(Uuid::new_v4());
        assert!(!entry.is_consistent());
        entry.entry_type = FinancialEntryType::Reversal;
        assert!(entry.is_consistent());
    }

    fn stored(entry_type: FinancialEntryType) -> FinancialEntry {
        FinancialEntry {
            id: Uuid::new_v4(),
            member_id: Uuid::new_v4(),
            order_id: None,
            payment_id: None,
            surplus_id: None,
            reverses_entry_id: None,
            entry_type,
            amount_cents: 2000,
            reference_note: None,
            created_by: Uuid::new_v4(),
            created_at: OffsetDateTime::now_utc(),
        }
    }

    #[test]
    fn debits_subtract_and_credits_add_to_the_balance() {
        assert_eq!(
            stored(FinancialEntryType::PurchaseDebit).balance_delta_cents(None),
            Some(-2000)
        );
        assert_eq!(
            stored(FinancialEntryType::AdjustmentDebit).balance_delta_cents(None),
            Some(-2000)
        );
        assert_eq!(
            stored(FinancialEntryType::PaymentCredit).balance_delta_cents(None),
            Some(2000)
        );
        assert_eq!(
            stored(FinancialEntryType::AdjustmentCredit).balance_delta_cents(None),
            Some(2000)
        );
        assert_eq!(
            stored(FinancialEntryType::SurplusCredit).balance_delta_cents(None),
            Some(2000)
        );
    }

    #[test]
    fn reversal_inverts_the_sign_of_the_original_entry() {
        let reversal = stored(FinancialEntryType::Reversal);
        assert_eq!(
            reversal.balance_delta_cents(Some(FinancialEntryType::PurchaseDebit)),
            Some(2000)
        );
        assert_eq!(
            reversal.balance_delta_cents(Some(FinancialEntryType::PaymentCredit)),
            Some(-2000)
        );
    }

    #[test]
    fn reversal_without_a_valid_original_is_rejected() {
        let reversal = stored(FinancialEntryType::Reversal);
        assert_eq!(reversal.balance_delta_cents(None), None);
        assert_eq!(
            reversal.balance_delta_cents(Some(FinancialEntryType::Reversal)),
            None
        );
    }

    #[test]
    fn entry_type_discriminants_match_the_migration() {
        assert_eq!(FinancialEntryType::PurchaseDebit.as_i16(), 1);
        assert_eq!(FinancialEntryType::Reversal.as_i16(), 3);
        assert_eq!(FinancialEntryType::SurplusCredit.as_i16(), 6);
    }

}
