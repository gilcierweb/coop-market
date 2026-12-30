use diesel::{Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::db::schema::purchase_request_items;

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable, ToSchema)]
#[diesel(table_name = purchase_request_items)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct PurchaseRequestItem {
    #[serde(default)]
    pub id: Uuid,
    pub purchase_request_id: Uuid,
    pub product_id: Uuid,
    pub quantity: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, ToSchema)]
#[diesel(table_name = purchase_request_items)]
pub struct NewPurchaseRequestItem {
    pub purchase_request_id: Uuid,
    pub product_id: Uuid,
    pub quantity: i32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_every_column_of_purchase_request_items() {
        use diesel::prelude::*;
        let _select =
            purchase_request_items::table
                .select(<PurchaseRequestItem as diesel::prelude::SelectableHelper<
                diesel::pg::Pg,
            >>::as_select());
    }

    #[test]
    fn item_has_no_timestamps() {
        let value = serde_json::to_value(NewPurchaseRequestItem {
            purchase_request_id: Uuid::new_v4(),
            product_id: Uuid::new_v4(),
            quantity: 10,
        })
        .expect("serialize");
        assert_eq!(value["quantity"], 10);
        assert!(value.get("created_at").is_none());
    }
}
