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

// Field-level rules shared by create and update. They are the business
// rules that used to live in database CHECK constraints: prices are positive
// whole cents, the member discount is 0 to 50 percent, thresholds never go
// negative and a barcode is a real EAN/UPC digit string.

fn validate_product_name(name: &str) -> AppResult<()> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation(
            t!("admin.products.validation.name_required").into_owned(),
        ));
    }
    if trimmed.chars().count() > PRODUCT_NAME_MAX_CHARS {
        return Err(AppError::Validation(
            t!("admin.products.validation.name_too_long").into_owned(),
        ));
    }
    Ok(())
}

fn validate_market_price(market_price_cents: i64) -> AppResult<()> {
    if market_price_cents <= 0 {
        return Err(AppError::Validation(
            t!("admin.products.validation.market_price_positive").into_owned(),
        ));
    }
    Ok(())
}

fn validate_cost_price(cost_price_cents: Option<i64>) -> AppResult<()> {
    if cost_price_cents.is_some_and(|cost| cost <= 0) {
        return Err(AppError::Validation(
            t!("admin.products.validation.cost_price_positive").into_owned(),
        ));
    }
    Ok(())
}

fn validate_discount(discount_percent: i16) -> AppResult<()> {
    if !(DISCOUNT_MIN_PERCENT..=DISCOUNT_MAX_PERCENT).contains(&discount_percent) {
        return Err(AppError::Validation(
            t!("admin.products.validation.discount_range").into_owned(),
        ));
    }
    Ok(())
}

fn validate_barcode(barcode: Option<&str>) -> AppResult<()> {
    if let Some(barcode) = barcode {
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
    Ok(())
}

fn validate_brand(brand: Option<&str>) -> AppResult<()> {
    if brand.is_some_and(|value| value.chars().count() > PRODUCT_BRAND_MAX_CHARS) {
        return Err(AppError::Validation(
            t!("admin.products.validation.brand_too_long").into_owned(),
        ));
    }
    Ok(())
}

fn validate_description(description: Option<&str>) -> AppResult<()> {
    if description.is_some_and(|value| value.chars().count() > PRODUCT_DESCRIPTION_MAX_CHARS) {
        return Err(AppError::Validation(
            t!("admin.products.validation.description_too_long").into_owned(),
        ));
    }
    Ok(())
}

fn validate_non_negative_stock(quantity: i32, key: &str) -> AppResult<()> {
    if quantity < 0 {
        return Err(AppError::Validation(t!(key).into_owned()));
    }
    Ok(())
}

/// Trims a name and turns blank optional text into `None` so the database
/// never stores whitespace-only descriptions, brands or barcodes.
fn normalize_optional_text(value: Option<String>) -> Option<String> {
    value
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

impl NewProduct {
    /// Validates every create field against the shared product rules.
    pub fn validate(&self) -> AppResult<()> {
        validate_product_name(&self.name)?;
        validate_market_price(self.market_price_cents)?;
        validate_cost_price(self.cost_price_cents)?;
        validate_discount(self.discount_percent)?;
        validate_barcode(self.barcode.as_deref())?;
        validate_brand(self.brand.as_deref())?;
        validate_description(self.description.as_deref())?;
        validate_non_negative_stock(
            self.stock_quantity,
            "admin.products.validation.stock_negative",
        )?;
        validate_non_negative_stock(
            self.min_stock_quantity,
            "admin.products.validation.min_stock_negative",
        )?;
        Ok(())
    }
}

/// Full-form update of the editable product columns. `stock_quantity` is
/// deliberately absent: the cached balance moves only through
/// `stock_movements` / `InventoryService`, so an edit form can never rewrite
/// the ledger. Every field is present because the admin form submits the
/// whole product.
#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct UpdateProduct {
    pub unit_id: Uuid,
    pub category_id: Uuid,
    #[serde(default)]
    pub supplier_id: Option<Uuid>,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    pub unit_of_measure: UnitOfMeasure,
    pub market_price_cents: i64,
    #[serde(default)]
    pub cost_price_cents: Option<i64>,
    pub discount_percent: i16,
    #[serde(default)]
    pub barcode: Option<String>,
    #[serde(default)]
    pub brand: Option<String>,
    #[serde(default, with = "crate::utils::wire_time::date_option")]
    pub expires_on: Option<time::Date>,
    pub min_stock_quantity: i32,
    pub status: ProductStatus,
}

impl UpdateProduct {
    /// Applies the same text cleanup as the create form before validation and
    /// persistence.
    pub fn normalized(mut self) -> Self {
        self.name = self.name.trim().to_string();
        self.description = normalize_optional_text(self.description);
        self.barcode = normalize_optional_text(self.barcode);
        self.brand = normalize_optional_text(self.brand);
        self
    }

    /// Validates every update field against the shared product rules.
    pub fn validate(&self) -> AppResult<()> {
        validate_product_name(&self.name)?;
        validate_market_price(self.market_price_cents)?;
        validate_cost_price(self.cost_price_cents)?;
        validate_discount(self.discount_percent)?;
        validate_barcode(self.barcode.as_deref())?;
        validate_brand(self.brand.as_deref())?;
        validate_description(self.description.as_deref())?;
        validate_non_negative_stock(
            self.min_stock_quantity,
            "admin.products.validation.min_stock_negative",
        )?;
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

    fn update_sample() -> UpdateProduct {
        UpdateProduct {
            unit_id: Uuid::new_v4(),
            category_id: Uuid::new_v4(),
            supplier_id: None,
            name: "Arroz".to_string(),
            description: None,
            unit_of_measure: UnitOfMeasure::Kg,
            market_price_cents: 1000,
            cost_price_cents: Some(700),
            discount_percent: 20,
            barcode: Some("7891234567890".to_string()),
            brand: Some("Coop".to_string()),
            expires_on: None,
            min_stock_quantity: 5,
            status: ProductStatus::Active,
        }
    }

    #[test]
    fn update_validates_with_the_same_rules_as_create() {
        assert!(update_sample().validate().is_ok());

        let mut bad_discount = update_sample();
        bad_discount.discount_percent = 51;
        assert!(bad_discount.validate().is_err());

        let mut negative_min = update_sample();
        negative_min.min_stock_quantity = -1;
        assert!(negative_min.validate().is_err());

        let mut blank_name = update_sample();
        blank_name.name = "   ".to_string();
        assert!(blank_name.validate().is_err());

        let mut bad_barcode = update_sample();
        bad_barcode.barcode = Some("123".to_string());
        assert!(bad_barcode.validate().is_err());

        let mut zero_price = update_sample();
        zero_price.market_price_cents = 0;
        assert!(zero_price.validate().is_err());
    }

    #[test]
    fn update_normalization_trims_text_and_drops_blank_optionals() {
        let normalized = update_sample().normalized();
        // The sample has no blank optionals, so first assert trimming name.
        assert_eq!(normalized.name, "Arroz");

        let mut messy = update_sample();
        messy.name = "  Feijão  ".to_string();
        messy.description = Some("   ".to_string());
        messy.barcode = Some("  ".to_string());
        messy.brand = Some("  Coop  ".to_string());
        let normalized = messy.normalized();
        assert_eq!(normalized.name, "Feijão");
        assert_eq!(normalized.description, None);
        assert_eq!(normalized.barcode, None);
        assert_eq!(normalized.brand.as_deref(), Some("Coop"));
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
