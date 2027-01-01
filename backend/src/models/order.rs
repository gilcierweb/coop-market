use diesel::{Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::db::schema::orders;

crate::smallint_enum! {
    pub enum OrderStatus {
        Open = 1 => "open",
        Confirmed = 2 => "confirmed",
        PickedUp = 3 => "picked_up",
        Cancelled = 4 => "cancelled",
    }
}

crate::smallint_enum! {
    pub enum OrderPaymentMethod {
        Upfront = 1 => "upfront",
        MutualCredit = 2 => "mutual_credit",
        Pix = 3 => "pix",
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable, ToSchema)]
#[diesel(table_name = orders)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Order {
    #[serde(default)]
    pub id: Uuid,
    pub member_id: Uuid,
    pub unit_id: Uuid,
    pub status: OrderStatus,
    pub payment_method: OrderPaymentMethod,
    pub total_amount_cents: i64,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub updated_at: OffsetDateTime,
    pub pickup_code: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, ToSchema)]
#[diesel(table_name = orders)]
pub struct NewOrder {
    pub member_id: Uuid,
    pub unit_id: Uuid,
    #[serde(default)]
    pub status: OrderStatus,
    pub payment_method: OrderPaymentMethod,
    // Server-owned: the admin CRUD path overwrites this with a generated code,
    // so the field is optional on the wire and never trusted from the client.
    #[serde(default)]
    pub pickup_code: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_every_column_of_orders() {
        use diesel::prelude::*;
        let _select = orders::table.select(<Order as diesel::prelude::SelectableHelper<
            diesel::pg::Pg,
        >>::as_select());
    }

    #[test]
    fn status_and_payment_method_discriminants_match_the_migration() {
        assert_eq!(OrderStatus::Open.as_i16(), 1);
        assert_eq!(OrderStatus::PickedUp.as_i16(), 3);
        assert_eq!(OrderStatus::Cancelled.as_i16(), 4);
        assert_eq!(OrderPaymentMethod::Upfront.as_i16(), 1);
        assert_eq!(OrderPaymentMethod::MutualCredit.as_i16(), 2);
        assert_eq!(OrderPaymentMethod::Pix.as_i16(), 3);
        assert_eq!(
            OrderPaymentMethod::parse("mutual_credit"),
            Some(OrderPaymentMethod::MutualCredit)
        );
        assert_eq!(
            OrderPaymentMethod::parse("pix"),
            Some(OrderPaymentMethod::Pix)
        );
    }

    #[test]
    fn new_order_leaves_total_to_the_service() {
        let value = serde_json::to_value(NewOrder {
            member_id: Uuid::new_v4(),
            unit_id: Uuid::new_v4(),
            status: OrderStatus::Open,
            payment_method: OrderPaymentMethod::MutualCredit,
            pickup_code: "ABC12345".to_string(),
        })
        .expect("serialize");
        assert!(value.get("total_amount_cents").is_none());
    }
}
