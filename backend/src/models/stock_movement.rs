use diesel::{Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::db::schema::stock_movements;

crate::smallint_enum! {
    pub enum StockMovementType {
        PurchaseReceipt = 1 => "purchase_receipt",
        OrderReserved = 2 => "order_reserved",
        OrderReleased = 3 => "order_released",
        AdjustmentIn = 4 => "adjustment_in",
        AdjustmentOut = 5 => "adjustment_out",
    }
}

impl StockMovement {
    /// Signed change to `products.stock_quantity` for this movement.
    pub fn delta_quantity(&self) -> i32 {
        match self.movement_type {
            StockMovementType::PurchaseReceipt
            | StockMovementType::OrderReleased
            | StockMovementType::AdjustmentIn => self.quantity,
            StockMovementType::OrderReserved | StockMovementType::AdjustmentOut => -self.quantity,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable, ToSchema)]
#[diesel(table_name = stock_movements)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct StockMovement {
    #[serde(default)]
    pub id: Uuid,
    pub product_id: Uuid,
    pub movement_type: StockMovementType,
    pub quantity: i32,
    pub order_id: Option<Uuid>,
    pub purchase_request_id: Option<Uuid>,
    pub reference_note: Option<String>,
    pub created_by: Uuid,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, ToSchema)]
#[diesel(table_name = stock_movements)]
pub struct NewStockMovement {
    pub product_id: Uuid,
    pub movement_type: StockMovementType,
    pub quantity: i32,
    pub order_id: Option<Uuid>,
    pub purchase_request_id: Option<Uuid>,
    pub reference_note: Option<String>,
    pub created_by: Uuid,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_every_column_of_stock_movements() {
        use diesel::prelude::*;
        let _select =
            stock_movements::table.select(<StockMovement as diesel::prelude::SelectableHelper<
                diesel::pg::Pg,
            >>::as_select());
    }

    fn movement(movement_type: StockMovementType) -> StockMovement {
        StockMovement {
            id: Uuid::new_v4(),
            product_id: Uuid::new_v4(),
            movement_type,
            quantity: 4,
            order_id: None,
            purchase_request_id: None,
            reference_note: None,
            created_by: Uuid::new_v4(),
            created_at: OffsetDateTime::now_utc(),
        }
    }

    #[test]
    fn receipts_releases_and_adjustments_in_add_stock() {
        assert_eq!(
            movement(StockMovementType::PurchaseReceipt).delta_quantity(),
            4
        );
        assert_eq!(
            movement(StockMovementType::OrderReleased).delta_quantity(),
            4
        );
        assert_eq!(
            movement(StockMovementType::AdjustmentIn).delta_quantity(),
            4
        );
    }

    #[test]
    fn reservations_and_adjustments_out_remove_stock() {
        assert_eq!(
            movement(StockMovementType::OrderReserved).delta_quantity(),
            -4
        );
        assert_eq!(
            movement(StockMovementType::AdjustmentOut).delta_quantity(),
            -4
        );
    }

    #[test]
    fn movement_type_discriminants_match_the_migration() {
        assert_eq!(StockMovementType::PurchaseReceipt.as_i16(), 1);
        assert_eq!(StockMovementType::OrderReserved.as_i16(), 2);
        assert_eq!(StockMovementType::OrderReleased.as_i16(), 3);
        assert_eq!(StockMovementType::AdjustmentIn.as_i16(), 4);
        assert_eq!(StockMovementType::AdjustmentOut.as_i16(), 5);
    }
}
