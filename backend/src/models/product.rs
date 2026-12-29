use diesel::{Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use time::{OffsetDateTime};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::db::schema::products;

crate::smallint_enum! {
    pub enum UnitOfMeasure {
        Kg = 1 => "kg",
        G = 2 => "g",
        Literal = 3 => "l",
        Milliliter = 4 => "ml",
        Unit = 5 => "un",
        Pack = 6 => "pack",
        Dozen = 7 => "dozen",
        Box = 8 => "box",
    }
}

crate::smallint_enum! {
    pub enum ProductStatus {
        Active = 1 => "active",
        Inactive = 2 => "inactive",
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable, ToSchema)]
#[diesel(table_name = products)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Product {
    #[serde(default)]
    pub id: Uuid,
    pub unit_id: Uuid,
    pub category_id: Uuid,
    pub supplier_id: Option<Uuid>,
    pub name: String,
    pub unit_of_measure: UnitOfMeasure,
    pub market_price_cents: i64,
    pub member_price_cents: Option<i64>,
    pub discount_percent: i16,
    pub stock_quantity: i32,
    pub min_stock_quantity: i32,
    pub status: ProductStatus,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub updated_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, ToSchema)]
#[diesel(table_name = products)]
pub struct NewProduct {
    pub unit_id: Uuid,
    pub category_id: Uuid,
    pub supplier_id: Option<Uuid>,
    pub name: String,
    pub unit_of_measure: UnitOfMeasure,
    pub market_price_cents: i64,
    pub discount_percent: i16,
    #[serde(default)]
    pub stock_quantity: i32,
    #[serde(default)]
    pub min_stock_quantity: i32,
    #[serde(default)]
    pub status: ProductStatus,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_every_column_of_products() {
        use diesel::prelude::*;
        let _select = products::table.select(
            <Product as diesel::prelude::SelectableHelper<diesel::pg::Pg>>::as_select()
        );
    }

    fn sample() -> NewProduct {
        NewProduct {
            unit_id: Uuid::new_v4(),
            category_id: Uuid::new_v4(),
            supplier_id: None,
            name: "Arroz".to_string(),
            unit_of_measure: UnitOfMeasure::Kg,
            market_price_cents: 1000,
            discount_percent: 20,
            stock_quantity: 0,
            min_stock_quantity: 0,
            status: ProductStatus::Active,
        }
    }

    #[test]
    fn generated_member_price_is_never_writable() {
        let value = serde_json::to_value(sample()).expect("serialize");
        assert!(value.get("member_price_cents").is_none());
    }

    #[test]
    fn unit_of_measure_and_status_discriminants_match_the_migration() {
        assert_eq!(UnitOfMeasure::Kg.as_i16(), 1);
        assert_eq!(UnitOfMeasure::Box.as_i16(), 8);
        assert_eq!(UnitOfMeasure::parse("l"), Some(UnitOfMeasure::Literal));
        assert_eq!(ProductStatus::Active.as_i16(), 1);
        assert_eq!(ProductStatus::Inactive.as_i16(), 2);
    }

}
