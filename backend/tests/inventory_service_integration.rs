//! Integration tests for the inventory domain service.
//!
//! Stock is the cached `products.stock_quantity` maintained from append-only
//! `stock_movements` in one transaction. Reservations cannot oversell, and
//! crossing the minimum stock raises the low-stock signal the future alert
//! job consumes.

use deadpool::managed::Pool;
use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use diesel_async::pooled_connection::AsyncDieselConnectionManager;
use uuid::Uuid;

use backend::config::test_config::test_config;
use backend::models::category::NewCategory;
use backend::models::product::{NewProduct, ProductStatus, UnitOfMeasure};
use backend::models::unit::{NewUnit, UnitStatus};
use backend::security::SecurityService;
use backend::services::inventory_service::InventoryService;

type DbPool = Pool<AsyncDieselConnectionManager<diesel_async::AsyncPgConnection>>;

fn database_url() -> String {
    std::env::var("DATABASE_URL_TEST")
        .unwrap_or_else(|_| "postgres://postgres:gil123@localhost:5432/test_db".to_string())
}

struct InventoryFixture {
    pool: DbPool,
    user_id: Uuid,
    unit_id: Uuid,
    category_id: Uuid,
    product_id: Uuid,
}

impl InventoryFixture {
    async fn new(initial_stock: i32, min_stock: i32) -> (Self, backend::models::product::Product) {
        let manager =
            AsyncDieselConnectionManager::<diesel_async::AsyncPgConnection>::new(database_url());
        let pool: DbPool = Pool::builder(manager).max_size(4).build().expect("pool");

        let config = test_config();
        let security = SecurityService::from_config(&config).expect("security");
        let email = format!("stock-{}@example.com", Uuid::new_v4());
        let protected = security.protect_email(&email).expect("protect email");

        let mut conn = pool.get().await.expect("connection");
        let user_id = diesel::insert_into(backend::db::schema::users::table)
            .values((
                backend::db::schema::users::email_blind_index.eq(&protected.blind_index),
                backend::db::schema::users::email_encrypted.eq(&protected.encrypted),
                backend::db::schema::users::encryption_key_version.eq(protected.key_version),
                backend::db::schema::users::encrypted_password.eq("fixture-password-hash"),
                backend::db::schema::users::confirmed_at.eq(Some(time::OffsetDateTime::now_utc())),
            ))
            .returning(backend::db::schema::users::id)
            .get_result(&mut *conn)
            .await
            .expect("user");

        let unit = diesel::insert_into(backend::db::schema::units::table)
            .values(&NewUnit {
                name: format!("Stock Unit {}", Uuid::new_v4()),
                city: "Fortaleza".to_string(),
                state: "CE".to_string(),
                status: UnitStatus::Active,
            })
            .returning(backend::models::unit::Unit::as_returning())
            .get_result(&mut *conn)
            .await
            .expect("unit");

        let category = diesel::insert_into(backend::db::schema::categories::table)
            .values(&NewCategory {
                slug: format!("stock-cat-{}", Uuid::new_v4()),
                name: "Stock Category".to_string(),
            })
            .returning(backend::models::category::Category::as_returning())
            .get_result(&mut *conn)
            .await
            .expect("category");

        let product = diesel::insert_into(backend::db::schema::products::table)
            .values(&NewProduct {
                unit_id: unit.id,
                category_id: category.id,
                supplier_id: None,
                name: format!("Produto Estoque {}", Uuid::new_v4()),
                description: None,
                unit_of_measure: UnitOfMeasure::Unit,
                market_price_cents: 1000,
                cost_price_cents: None,
                discount_percent: 20,
                barcode: None,
                brand: None,
                expires_on: None,
                stock_quantity: initial_stock,
                min_stock_quantity: min_stock,
                status: ProductStatus::Active,
            })
            .returning(backend::models::product::Product::as_returning())
            .get_result(&mut *conn)
            .await
            .expect("product");

        (
            Self {
                pool,
                user_id,
                unit_id: unit.id,
                category_id: category.id,
                product_id: product.id,
            },
            product,
        )
    }

    fn service(&self) -> InventoryService {
        InventoryService::new(self.pool.clone())
    }

    async fn stock(&self) -> i32 {
        let mut conn = self.pool.get().await.expect("connection");
        backend::db::schema::products::table
            .find(self.product_id)
            .select(backend::db::schema::products::stock_quantity)
            .first(&mut *conn)
            .await
            .expect("stock")
    }

    async fn movement_count(&self) -> i64 {
        let mut conn = self.pool.get().await.expect("connection");
        backend::db::schema::stock_movements::table
            .filter(backend::db::schema::stock_movements::product_id.eq(self.product_id))
            .count()
            .get_result(&mut *conn)
            .await
            .expect("count")
    }

    async fn cleanup(self) {
        let mut conn = self.pool.get().await.expect("connection");
        use backend::db::schema::{categories, products, stock_movements, units, users};
        let _ = diesel::delete(
            stock_movements::table.filter(stock_movements::product_id.eq(self.product_id)),
        )
        .execute(&mut *conn)
        .await;
        let _ = diesel::delete(products::table.find(self.product_id))
            .execute(&mut *conn)
            .await;
        let _ = diesel::delete(categories::table.find(self.category_id))
            .execute(&mut *conn)
            .await;
        let _ = diesel::delete(units::table.find(self.unit_id))
            .execute(&mut *conn)
            .await;
        let _ = diesel::delete(users::table.find(self.user_id))
            .execute(&mut *conn)
            .await;
    }
}

#[actix_web::test]
async fn receive_increases_stock_and_records_a_receipt_movement() {
    let (fixture, _product) = InventoryFixture::new(0, 5).await;
    let service = fixture.service();

    let result = service
        .receive_stock(fixture.product_id, 10, fixture.user_id, None)
        .await
        .expect("receive");

    assert_eq!(result.product.stock_quantity, 10);
    assert_eq!(result.movement.quantity, 10);
    assert_eq!(fixture.stock().await, 10);
    assert_eq!(fixture.movement_count().await, 1);

    fixture.cleanup().await;
}

#[actix_web::test]
async fn reserve_decreases_stock_for_an_order() {
    let (fixture, _product) = InventoryFixture::new(0, 5).await;
    let service = fixture.service();
    service
        .receive_stock(fixture.product_id, 5, fixture.user_id, None)
        .await
        .expect("receive");

    let result = service
        .reserve_for_order(fixture.product_id, 3, None, fixture.user_id, None)
        .await
        .expect("reserve");

    assert_eq!(result.product.stock_quantity, 2);
    assert!(result.movement.order_id.is_none());
    assert_eq!(fixture.stock().await, 2);

    fixture.cleanup().await;
}

#[actix_web::test]
async fn reserve_more_than_available_fails_and_rolls_back() {
    let (fixture, _product) = InventoryFixture::new(0, 5).await;
    let service = fixture.service();
    service
        .receive_stock(fixture.product_id, 2, fixture.user_id, None)
        .await
        .expect("receive");

    let rejected = service
        .reserve_for_order(fixture.product_id, 5, None, fixture.user_id, None)
        .await;
    assert!(rejected.is_err(), "overselling must be refused");

    assert_eq!(fixture.stock().await, 2, "stock must not change on failure");
    assert_eq!(
        fixture.movement_count().await,
        1,
        "the rejected reservation leaves no movement"
    );

    fixture.cleanup().await;
}

#[actix_web::test]
async fn release_returns_reserved_stock() {
    let (fixture, _product) = InventoryFixture::new(0, 5).await;
    let service = fixture.service();

    service
        .receive_stock(fixture.product_id, 4, fixture.user_id, None)
        .await
        .expect("receive");
    service
        .reserve_for_order(fixture.product_id, 4, None, fixture.user_id, None)
        .await
        .expect("reserve");
    assert_eq!(fixture.stock().await, 0);

    let released = service
        .release_for_order(fixture.product_id, 4, None, fixture.user_id, None)
        .await
        .expect("release");
    assert_eq!(released.product.stock_quantity, 4);
    assert_eq!(fixture.stock().await, 4);

    fixture.cleanup().await;
}

#[actix_web::test]
async fn crossing_minimum_stock_flags_the_product_and_appears_in_low_stock_query() {
    let (fixture, _product) = InventoryFixture::new(0, 5).await;
    let service = fixture.service();
    service
        .receive_stock(fixture.product_id, 10, fixture.user_id, None)
        .await
        .expect("receive");

    let after_reserve = service
        .reserve_for_order(fixture.product_id, 8, None, fixture.user_id, None)
        .await
        .expect("reserve");
    assert_eq!(after_reserve.product.stock_quantity, 2);
    assert!(
        after_reserve.below_minimum,
        "stock 2 below minimum 5 must raise the low-stock signal"
    );

    let low_stock = service
        .low_stock_products(Some(fixture.unit_id))
        .await
        .expect("low stock query");
    assert!(
        low_stock
            .iter()
            .any(|product| product.id == fixture.product_id),
        "the low-stock report contains the product"
    );

    fixture.cleanup().await;
}

#[actix_web::test]
async fn overflowing_receipt_quantity_fails_cleanly_without_panic_or_partial_write() {
    // A tampered client or staff request can carry i32::MAX. Stock 1 plus
    // i32::MAX overflows plain i32 addition: debug/test builds panic and
    // release builds wrap. The service must reject it as a validation error
    // and roll the movement insert back in every build profile.
    let (fixture, _product) = InventoryFixture::new(1, 5).await;
    let service = fixture.service();

    let result = service
        .receive_stock(fixture.product_id, i32::MAX, fixture.user_id, None)
        .await;

    assert!(
        matches!(result, Err(backend::errors::AppError::Validation(_))),
        "an overflowing quantity must be a validation error, got {result:?}"
    );
    assert_eq!(fixture.stock().await, 1, "stock stays unchanged");
    assert_eq!(
        fixture.movement_count().await,
        0,
        "the rolled-back movement must not persist"
    );

    fixture.cleanup().await;
}

#[actix_web::test]
async fn manual_adjustments_move_stock_in_both_directions() {
    let (fixture, _product) = InventoryFixture::new(10, 5).await;
    let service = fixture.service();

    let adjustment_out = service
        .record_manual(
            fixture.product_id,
            backend::models::stock_movement::StockMovementType::AdjustmentOut,
            4,
            fixture.user_id,
            Some("physical count".to_string()),
        )
        .await
        .expect("adjustment out");
    assert_eq!(adjustment_out.product.stock_quantity, 6);
    assert_eq!(
        adjustment_out.movement.movement_type.as_i16(),
        backend::models::stock_movement::StockMovementType::AdjustmentOut.as_i16()
    );

    let adjustment_in = service
        .record_manual(
            fixture.product_id,
            backend::models::stock_movement::StockMovementType::AdjustmentIn,
            3,
            fixture.user_id,
            None,
        )
        .await
        .expect("adjustment in");
    assert_eq!(adjustment_in.product.stock_quantity, 9);
    assert_eq!(fixture.stock().await, 9);
    assert_eq!(fixture.movement_count().await, 2);

    fixture.cleanup().await;
}

#[actix_web::test]
async fn manual_recording_accepts_supplier_receipts() {
    let (fixture, _product) = InventoryFixture::new(0, 5).await;
    let service = fixture.service();

    let result = service
        .record_manual(
            fixture.product_id,
            backend::models::stock_movement::StockMovementType::PurchaseReceipt,
            7,
            fixture.user_id,
            None,
        )
        .await
        .expect("manual receipt");

    assert_eq!(result.product.stock_quantity, 7);
    assert_eq!(
        result.movement.movement_type.as_i16(),
        backend::models::stock_movement::StockMovementType::PurchaseReceipt.as_i16()
    );

    fixture.cleanup().await;
}

#[actix_web::test]
async fn manual_adjustment_cannot_oversell() {
    let (fixture, _product) = InventoryFixture::new(2, 0).await;
    let service = fixture.service();

    let rejected = service
        .record_manual(
            fixture.product_id,
            backend::models::stock_movement::StockMovementType::AdjustmentOut,
            5,
            fixture.user_id,
            None,
        )
        .await;

    assert!(
        matches!(rejected, Err(backend::errors::AppError::Validation(_))),
        "an adjustment out beyond the balance must be a validation error, got {rejected:?}"
    );
    assert_eq!(fixture.stock().await, 2, "stock must not change on failure");
    assert_eq!(
        fixture.movement_count().await,
        0,
        "the rejected adjustment leaves no movement"
    );

    fixture.cleanup().await;
}

#[actix_web::test]
async fn manual_recording_refuses_system_managed_types() {
    let (fixture, _product) = InventoryFixture::new(10, 5).await;
    let service = fixture.service();

    for system_type in [
        backend::models::stock_movement::StockMovementType::OrderReserved,
        backend::models::stock_movement::StockMovementType::OrderReleased,
    ] {
        let rejected = service
            .record_manual(fixture.product_id, system_type, 1, fixture.user_id, None)
            .await;
        assert!(
            matches!(rejected, Err(backend::errors::AppError::Validation(_))),
            "the order lifecycle owns reservation types, got {rejected:?}"
        );
    }

    assert_eq!(fixture.stock().await, 10, "stock stays untouched");
    assert_eq!(fixture.movement_count().await, 0);

    fixture.cleanup().await;
}

#[actix_web::test]
async fn low_stock_report_skips_inactive_products() {
    let (fixture, _product) = InventoryFixture::new(0, 5).await;
    let service = fixture.service();

    // An inactive product below its minimum must stay out of the report: the
    // cooperative only acts on what members can actually order.
    let mut conn = fixture.pool.get().await.expect("connection");
    let inactive = diesel::insert_into(backend::db::schema::products::table)
        .values(&backend::models::product::NewProduct {
            unit_id: fixture.unit_id,
            category_id: fixture.category_id,
            supplier_id: None,
            name: format!("Inactive Low Stock {}", Uuid::new_v4()),
            description: None,
            unit_of_measure: UnitOfMeasure::Unit,
            market_price_cents: 500,
            cost_price_cents: None,
            discount_percent: 20,
            barcode: None,
            brand: None,
            expires_on: None,
            stock_quantity: 0,
            min_stock_quantity: 5,
            status: ProductStatus::Inactive,
        })
        .returning(backend::models::product::Product::as_returning())
        .get_result(&mut *conn)
        .await
        .expect("inactive product");

    let report = service
        .low_stock_products(Some(fixture.unit_id))
        .await
        .expect("low stock query");
    assert!(
        report
            .iter()
            .any(|product| product.id == fixture.product_id),
        "the active product below minimum is reported"
    );
    assert!(
        !report.iter().any(|product| product.id == inactive.id),
        "the inactive product stays out of the report"
    );

    diesel::delete(backend::db::schema::products::table.find(inactive.id))
        .execute(&mut *conn)
        .await
        .expect("delete inactive product");
    fixture.cleanup().await;
}
