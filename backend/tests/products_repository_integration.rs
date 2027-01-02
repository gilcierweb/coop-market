//! Integration tests for the products repository update path.
//!
//! The update changes every editable catalog column but never the cached
//! stock balance: that number moves through stock movements only.

use deadpool::managed::Pool;
use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use diesel_async::pooled_connection::AsyncDieselConnectionManager;
use uuid::Uuid;

use backend::models::category::NewCategory;
use backend::models::product::{NewProduct, ProductStatus, UnitOfMeasure, UpdateProduct};
use backend::models::unit::{NewUnit, UnitStatus};
use backend::repositories::products_repository::ProductsRepository;
use backend::repositories::traits::products_trait::IProductRepository;

type DbPool = Pool<AsyncDieselConnectionManager<diesel_async::AsyncPgConnection>>;

fn database_url() -> String {
    std::env::var("DATABASE_URL_TEST")
        .unwrap_or_else(|_| "postgres://postgres:gil123@localhost:5432/test_db".to_string())
}

async fn seed_unit_category(pool: &DbPool) -> (Uuid, Uuid) {
    let mut conn = pool.get().await.expect("connection");
    let unit = diesel::insert_into(backend::db::schema::units::table)
        .values(&NewUnit {
            name: format!("Products Repo Unit {}", Uuid::new_v4()),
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
            slug: format!("products-repo-{}", Uuid::new_v4()),
            name: "Products Repo Category".to_string(),
        })
        .returning(backend::models::category::Category::as_returning())
        .get_result(&mut *conn)
        .await
        .expect("category");

    (unit.id, category.id)
}

async fn seed_product(pool: &DbPool, unit_id: Uuid, category_id: Uuid) -> Uuid {
    let mut conn = pool.get().await.expect("connection");
    diesel::insert_into(backend::db::schema::products::table)
        .values(&NewProduct {
            unit_id,
            category_id,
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
            stock_quantity: 10,
            min_stock_quantity: 2,
            status: ProductStatus::Active,
        })
        .returning(backend::models::product::Product::as_returning())
        .get_result(&mut *conn)
        .await
        .expect("product")
        .id
}

#[actix_web::test]
async fn update_persists_every_editable_column_without_touching_stock() {
    let manager =
        AsyncDieselConnectionManager::<diesel_async::AsyncPgConnection>::new(database_url());
    let pool: DbPool = Pool::builder(manager).max_size(4).build().expect("pool");
    let (unit_id, category_id) = seed_unit_category(&pool).await;
    let product_id = seed_product(&pool, unit_id, category_id).await;
    let repository = ProductsRepository::new(pool.clone());

    let expiry = time::Date::from_calendar_date(2027, time::Month::June, 30).expect("date");
    let changes = UpdateProduct {
        unit_id,
        category_id,
        supplier_id: None,
        name: "Arroz Integral".to_string(),
        description: Some("Tipo 1".to_string()),
        unit_of_measure: UnitOfMeasure::Pack,
        market_price_cents: 1200,
        cost_price_cents: Some(850),
        discount_percent: 10,
        barcode: Some("7891234567890".to_string()),
        brand: Some("Coop".to_string()),
        expires_on: Some(expiry),
        min_stock_quantity: 4,
        status: ProductStatus::Inactive,
    };

    let updated = repository
        .update(&product_id, &changes)
        .await
        .expect("update");

    assert_eq!(updated.name, "Arroz Integral");
    assert_eq!(updated.description.as_deref(), Some("Tipo 1"));
    assert_eq!(updated.unit_of_measure, UnitOfMeasure::Pack);
    assert_eq!(updated.market_price_cents, 1200);
    assert_eq!(updated.cost_price_cents, Some(850));
    assert_eq!(updated.discount_percent, 10);
    assert_eq!(updated.barcode.as_deref(), Some("7891234567890"));
    assert_eq!(updated.brand.as_deref(), Some("Coop"));
    assert_eq!(updated.expires_on, Some(expiry));
    assert_eq!(updated.min_stock_quantity, 4);
    assert_eq!(updated.status, ProductStatus::Inactive);
    // The balance is ledger-owned: the update changeset has no stock column.
    assert_eq!(updated.stock_quantity, 10);

    let reloaded = repository.find(&product_id).await.expect("reload");
    assert_eq!(reloaded.name, "Arroz Integral");
    assert_eq!(reloaded.stock_quantity, 10);

    let mut conn = pool.get().await.expect("connection");
    diesel::delete(
        backend::db::schema::products::table
            .filter(backend::db::schema::products::id.eq(product_id)),
    )
    .execute(&mut *conn)
    .await
    .expect("delete product");
    diesel::delete(
        backend::db::schema::categories::table
            .filter(backend::db::schema::categories::id.eq(category_id)),
    )
    .execute(&mut *conn)
    .await
    .expect("delete category");
    diesel::delete(
        backend::db::schema::units::table.filter(backend::db::schema::units::id.eq(unit_id)),
    )
    .execute(&mut *conn)
    .await
    .expect("delete unit");
}
