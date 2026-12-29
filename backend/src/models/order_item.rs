use diesel::{Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use time::{OffsetDateTime};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::db::schema::order_items;

impl OrderItem {
    /// Line total from the price snapshot taken when the order was placed.
    pub fn line_total_cents(&self) -> i64 {
        i64::from(self.quantity) * self.unit_price_cents
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable, ToSchema)]
#[diesel(table_name = order_items)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct OrderItem {
    #[serde(default)]
    pub id: Uuid,
    pub order_id: Uuid,
    pub product_id: Uuid,
    pub quantity: i32,
    pub unit_price_cents: i64,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, ToSchema)]
#[diesel(table_name = order_items)]
pub struct NewOrderItem {
    pub order_id: Uuid,
    pub product_id: Uuid,
    pub quantity: i32,
    pub unit_price_cents: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_every_column_of_order_items() {
        use diesel::prelude::*;
        let _select = order_items::table.select(
            <OrderItem as diesel::prelude::SelectableHelper<diesel::pg::Pg>>::as_select()
        );
    }

    #[test]
    fn line_total_multiplies_quantity_by_snapshot_price() {
        let item = OrderItem {
            id: Uuid::new_v4(),
            order_id: Uuid::new_v4(),
            product_id: Uuid::new_v4(),
            quantity: 3,
            unit_price_cents: 800,
            created_at: OffsetDateTime::now_utc(),
        };
        assert_eq!(item.line_total_cents(), 2400);
    }

}
