use diesel::{Insertable, Queryable, Selectable};
use rust_i18n::t;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::db::schema::products;
use crate::errors::{AppError, AppResult};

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

// The catalog limits the application enforces now that the value rules no
// longer live in database CHECK constraints.
pub const DISCOUNT_MIN_PERCENT: i16 = 0;
pub const DISCOUNT_MAX_PERCENT: i16 = 50;
pub const PRODUCT_NAME_MAX_CHARS: usize = 255;
pub const PRODUCT_DESCRIPTION_MAX_CHARS: usize = 2000;
pub const PRODUCT_BRAND_MAX_CHARS: usize = 255;
pub const PRODUCT_BARCODE_MIN_DIGITS: usize = 12;
pub const PRODUCT_BARCODE_MAX_DIGITS: usize = 14;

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
    pub description: Option<String>,
    pub unit_of_measure: UnitOfMeasure,
    pub market_price_cents: i64,
    pub cost_price_cents: Option<i64>,
    pub discount_percent: i16,
    pub barcode: Option<String>,
    pub brand: Option<String>,
    #[serde(with = "crate::utils::wire_time::date_option")]
    pub expires_on: Option<time::Date>,
    pub stock_quantity: i32,
    pub min_stock_quantity: i32,
    pub status: ProductStatus,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub updated_at: OffsetDateTime,
}

impl Product {
    /// The cooperative price: market price minus the member discount. Integer
    /// division truncates toward zero, the same rule the historical generated
    /// column used, so order snapshots keep matching what members saw.
    pub fn member_price_cents(&self) -> i64 {
        self.market_price_cents - (self.market_price_cents * i64::from(self.discount_percent)) / 100
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, ToSchema)]
#[diesel(table_name = products)]
pub struct NewProduct {
    pub unit_id: Uuid,
    pub category_id: Uuid,
    pub supplier_id: Option<Uuid>,
    pub name: String,
    pub description: Option<String>,
    pub unit_of_measure: UnitOfMeasure,
    pub market_price_cents: i64,
    pub cost_price_cents: Option<i64>,
    pub discount_percent: i16,
    pub barcode: Option<String>,
    pub brand: Option<String>,
    #[serde(default, with = "crate::utils::wire_time::date_option")]
    pub expires_on: Option<time::Date>,
    #[serde(default)]
    pub stock_quantity: i32,
    #[serde(default)]
    pub min_stock_quantity: i32,
    #[serde(default)]
    pub status: ProductStatus,
}

impl NewProduct {
    /// The business rules that used to live in database CHECK constraints.
    /// Prices are positive whole cents, the member discount is 0 to 50
    /// percent, stock never goes negative, and a barcode is a real EAN/UPC
    /// digit string. The first violation fails with a localized message.
    pub fn validate(&self) -> AppResult<()> {
        let name = self.name.trim();
        if name.is_empty() {
            return Err(AppError::Validation(
                t!("admin.products.validation.name_required").into_owned(),
            ));
        }
        if name.chars().count() > PRODUCT_NAME_MAX_CHARS {
            return Err(AppError::Validation(
                t!("admin.products.validation.name_too_long").into_owned(),
            ));
        }
        if self.market_price_cents <= 0 {
            return Err(AppError::Validation(
                t!("admin.products.validation.market_price_positive").into_owned(),
            ));
        }
        if self.cost_price_cents.is_some_and(|cost| cost <= 0) {
            return Err(AppError::Validation(
                t!("admin.products.validation.cost_price_positive").into_owned(),
            ));
        }
        if !(DISCOUNT_MIN_PERCENT..=DISCOUNT_MAX_PERCENT).contains(&self.discount_percent) {
            return Err(AppError::Validation(
                t!("admin.products.validation.discount_range").into_owned(),
            ));
        }
        if let Some(barcode) = self.barcode.as_deref() {
            let digits = barcode.len();
            let all_digits = barcode.chars().all(|character| character.is_ascii_digit());
            let digit_count_ok =
                (PRODUCT_BARCODE_MIN_DIGITS..=PRODUCT_BARCODE_MAX_DIGITS).contains(&digits);
            if !all_digits || !digit_count_ok {
                return Err(AppError::Validation(
                    t!("admin.products.validation.barcode_invalid").into_owned(),
                ));
            }
        }
        if self
            .brand
            .as_deref()
            .is_some_and(|brand| brand.chars().count() > PRODUCT_BRAND_MAX_CHARS)
        {
            return Err(AppError::Validation(
                t!("admin.products.validation.brand_too_long").into_owned(),
            ));
        }
        if self
            .description
            .as_deref()
            .is_some_and(|description| description.chars().count() > PRODUCT_DESCRIPTION_MAX_CHARS)
        {
            return Err(AppError::Validation(
                t!("admin.products.validation.description_too_long").into_owned(),
            ));
        }
        if self.stock_quantity < 0 {
            return Err(AppError::Validation(
                t!("admin.products.validation.stock_negative").into_owned(),
            ));
        }
        if self.min_stock_quantity < 0 {
            return Err(AppError::Validation(
                t!("admin.products.validation.min_stock_negative").into_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_every_column_of_products() {
        use diesel::prelude::*;
        let _select = products::table.select(<Product as diesel::prelude::SelectableHelper<
            diesel::pg::Pg,
        >>::as_select());
    }

    fn sample() -> NewProduct {
        NewProduct {
            unit_id: Uuid::new_v4(),
            category_id: Uuid::new_v4(),
            supplier_id: None,
            name: "Arroz".to_string(),
            description: None,
            unit_of_measure: UnitOfMeasure::Kg,
            market_price_cents: 1000,
            cost_price_cents: None,
            discount_percent: 20,
            barcode: None,
            brand: None,
            expires_on: None,
            stock_quantity: 0,
            min_stock_quantity: 0,
            status: ProductStatus::Active,
        }
    }

    fn product_with(market_price_cents: i64, discount_percent: i16) -> Product {
        let now = OffsetDateTime::now_utc();
        Product {
            id: Uuid::new_v4(),
            unit_id: Uuid::new_v4(),
            category_id: Uuid::new_v4(),
            supplier_id: None,
            name: "Arroz".to_string(),
            description: None,
            unit_of_measure: UnitOfMeasure::Kg,
            market_price_cents,
            cost_price_cents: None,
            discount_percent,
            barcode: None,
            brand: None,
            expires_on: None,
            stock_quantity: 0,
            min_stock_quantity: 0,
            status: ProductStatus::Active,
            created_at: now,
            updated_at: now,
        }
    }

    #[test]
    fn member_price_truncates_like_the_old_generated_column() {
        assert_eq!(product_with(1000, 20).member_price_cents(), 800);
        assert_eq!(product_with(1000, 0).member_price_cents(), 1000);
        assert_eq!(product_with(1000, 50).member_price_cents(), 500);
        // 999 * 15 / 100 = 149.85; PostgreSQL truncated to 149, and Rust
        // integer division must land on the same number.
        assert_eq!(product_with(999, 15).member_price_cents(), 850);
    }

    #[test]
    fn validate_accepts_a_complete_product() {
        assert!(sample().validate().is_ok());
    }

    #[test]
    fn validate_accepts_the_discount_boundaries_and_zero() {
        for discount in [DISCOUNT_MIN_PERCENT, 10, DISCOUNT_MAX_PERCENT] {
            let mut product = sample();
            product.discount_percent = discount;
            assert!(product.validate().is_ok(), "discount {discount}");
        }
    }

    #[test]
    fn validate_rejects_the_rules_that_used_to_live_in_the_database() {
        let mut product = sample();
        product.discount_percent = DISCOUNT_MAX_PERCENT + 1;
        assert!(product.validate().is_err(), "discount above 50");

        let mut product = sample();
        product.discount_percent = DISCOUNT_MIN_PERCENT - 1;
        assert!(product.validate().is_err(), "discount below 0");

        let mut product = sample();
        product.market_price_cents = 0;
        assert!(product.validate().is_err(), "zero market price");

        let mut product = sample();
        product.cost_price_cents = Some(0);
        assert!(product.validate().is_err(), "zero cost price");

        let mut product = sample();
        product.stock_quantity = -1;
        assert!(product.validate().is_err(), "negative stock");

        let mut product = sample();
        product.min_stock_quantity = -1;
        assert!(product.validate().is_err(), "negative minimum stock");

        let mut product = sample();
        product.name = "   ".to_string();
        assert!(product.validate().is_err(), "blank name");

        let mut product = sample();
        product.name = "a".repeat(PRODUCT_NAME_MAX_CHARS + 1);
        assert!(product.validate().is_err(), "overlong name");
    }

    #[test]
    fn validate_checks_barcode_shape_when_present() {
        let mut product = sample();
        product.barcode = Some("1234567890123".to_string());
        assert!(product.validate().is_ok(), "EAN-13");

        let mut product = sample();
        product.barcode = Some("123456789012".to_string());
        assert!(product.validate().is_ok(), "UPC-A");

        let mut product = sample();
        product.barcode = Some("12345678901234".to_string());
        assert!(product.validate().is_ok(), "EAN-14");

        for invalid in ["", "12345678901", "123456789012345", "123456789012a"] {
            let mut product = sample();
            product.barcode = Some(invalid.to_string());
            assert!(product.validate().is_err(), "barcode {invalid}");
        }
    }

    #[test]
    fn validate_checks_optional_text_limits() {
        let mut product = sample();
        product.brand = Some("a".repeat(PRODUCT_BRAND_MAX_CHARS + 1));
        assert!(product.validate().is_err(), "overlong brand");

        let mut product = sample();
        product.description = Some("a".repeat(PRODUCT_DESCRIPTION_MAX_CHARS + 1));
        assert!(product.validate().is_err(), "overlong description");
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
