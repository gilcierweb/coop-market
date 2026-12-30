use diesel::{Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::db::schema::supplier_quote_items;

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable, ToSchema)]
#[diesel(table_name = supplier_quote_items)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct SupplierQuoteItem {
    #[serde(default)]
    pub id: Uuid,
    pub quote_id: Uuid,
    pub purchase_request_item_id: Uuid,
    pub unit_price_cents: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, ToSchema)]
#[diesel(table_name = supplier_quote_items)]
pub struct NewSupplierQuoteItem {
    pub quote_id: Uuid,
    pub purchase_request_item_id: Uuid,
    pub unit_price_cents: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_every_column_of_supplier_quote_items() {
        use diesel::prelude::*;
        let _select =
            supplier_quote_items::table
                .select(<SupplierQuoteItem as diesel::prelude::SelectableHelper<
                    diesel::pg::Pg,
                >>::as_select());
    }

    #[test]
    fn quote_item_carries_the_unit_price_snapshot() {
        let value = serde_json::to_value(NewSupplierQuoteItem {
            quote_id: Uuid::new_v4(),
            purchase_request_item_id: Uuid::new_v4(),
            unit_price_cents: 750,
        })
        .expect("serialize");
        assert_eq!(value["unit_price_cents"], 750);
    }
}
