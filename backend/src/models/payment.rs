use diesel::{Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use time::{OffsetDateTime};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::db::schema::payments;

crate::smallint_enum! {
    pub enum PaymentPurpose {
        CapitalShare = 1 => "capital_share",
        CreditSettlement = 2 => "credit_settlement",
        Order = 3 => "order",
    }
}

crate::smallint_enum! {
    pub enum PaymentMethod {
        Pix = 1 => "pix",
        Card = 2 => "card",
        Cash = 3 => "cash",
        BankTransfer = 4 => "bank_transfer",
    }
}

crate::smallint_enum! {
    pub enum PaymentStatus {
        Pending = 1 => "pending",
        Confirmed = 2 => "confirmed",
        Failed = 3 => "failed",
        Refunded = 4 => "refunded",
    }
}

impl NewPayment {
    /// Each purpose has exactly one valid target shape. The database holds no
    /// enum CHECK, so the model owns this cross-field invariant.
    pub fn is_consistent(&self) -> bool {
        match self.purpose {
            PaymentPurpose::CapitalShare => {
                self.capital_share_id.is_some() && self.order_id.is_none()
            }
            PaymentPurpose::CreditSettlement => {
                self.capital_share_id.is_none() && self.order_id.is_none()
            }
            PaymentPurpose::Order => {
                self.order_id.is_some() && self.capital_share_id.is_none()
            }
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable, ToSchema)]
#[diesel(table_name = payments)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Payment {
    #[serde(default)]
    pub id: Uuid,
    pub member_id: Uuid,
    pub purpose: PaymentPurpose,
    pub order_id: Option<Uuid>,
    pub capital_share_id: Option<Uuid>,
    pub amount_cents: i64,
    pub method: PaymentMethod,
    pub status: PaymentStatus,
    pub gateway_reference: Option<String>,
    #[serde(with = "crate::utils::wire_time::option")]
    pub paid_at: Option<OffsetDateTime>,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub updated_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, ToSchema)]
#[diesel(table_name = payments)]
pub struct NewPayment {
    pub member_id: Uuid,
    pub purpose: PaymentPurpose,
    pub order_id: Option<Uuid>,
    pub capital_share_id: Option<Uuid>,
    pub amount_cents: i64,
    pub method: PaymentMethod,
    #[serde(default)]
    pub status: PaymentStatus,
    pub gateway_reference: Option<String>,
    #[serde(with = "crate::utils::wire_time::option")]
    pub paid_at: Option<OffsetDateTime>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_every_column_of_payments() {
        use diesel::prelude::*;
        let _select = payments::table.select(
            <Payment as diesel::prelude::SelectableHelper<diesel::pg::Pg>>::as_select()
        );
    }

    fn sample() -> NewPayment {
        NewPayment {
            member_id: Uuid::new_v4(),
            purpose: PaymentPurpose::CapitalShare,
            order_id: None,
            capital_share_id: Some(Uuid::new_v4()),
            amount_cents: 5000,
            method: PaymentMethod::Pix,
            status: PaymentStatus::Pending,
            gateway_reference: None,
            paid_at: None,
        }
    }

    #[test]
    fn capital_share_payment_requires_only_capital_share_id() {
        let mut payment = sample();
        assert!(payment.is_consistent());
        payment.order_id = Some(Uuid::new_v4());
        assert!(!payment.is_consistent());
        payment.capital_share_id = None;
        assert!(!payment.is_consistent());
    }

    #[test]
    fn credit_settlement_payment_requires_no_target_id() {
        let mut payment = sample();
        payment.purpose = PaymentPurpose::CreditSettlement;
        payment.capital_share_id = None;
        assert!(payment.is_consistent());
        payment.order_id = Some(Uuid::new_v4());
        assert!(!payment.is_consistent());
    }

    #[test]
    fn order_payment_requires_only_order_id() {
        let mut payment = sample();
        payment.purpose = PaymentPurpose::Order;
        payment.order_id = Some(Uuid::new_v4());
        assert!(!payment.is_consistent());
        payment.capital_share_id = None;
        assert!(payment.is_consistent());
    }

    #[test]
    fn payment_enums_match_the_migration() {
        assert_eq!(PaymentPurpose::Order.as_i16(), 3);
        assert_eq!(PaymentMethod::BankTransfer.as_i16(), 4);
        assert_eq!(PaymentStatus::Refunded.as_i16(), 4);
    }

}
