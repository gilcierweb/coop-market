//! Integration tests for the public portal catalog.
//!
//! The catalog is the first member-facing slice: units, categories and active
//! products are readable without a JWT (the application API key and the rate
//! limiter still run in front of the real router). The stack here mounts only
//! the catalog controller, following the pattern of the other integration
//! suites.
//!
//! Prerequisites:
//! - Postgres running at DATABASE_URL_TEST with migrations applied.
//! - Redis running (AppContainer builds a Redis-backed cache pool).

use std::sync::Arc;

use actix_web::body::to_bytes;
use actix_web::http::StatusCode;
use actix_web::{App, dev::ServiceResponse, test, web};
use deadpool::managed::Pool;
use deadpool_redis::{Config as RedisConfig, Runtime};
use diesel::prelude::*;
use diesel_async::pooled_connection::AsyncDieselConnectionManager;
use diesel_async::{AsyncPgConnection, RunQueryDsl};
use serde_json::Value;
use uuid::Uuid;

use backend::config::test_config::test_config;
use backend::controllers::portal_catalog_controller;
use backend::models::category::{Category, NewCategory};
use backend::models::product::{NewProduct, Product, ProductStatus, UnitOfMeasure};
use backend::models::unit::{NewUnit, Unit, UnitStatus};
use backend::repositories::AppContainer;

type DbPool = Pool<AsyncDieselConnectionManager<AsyncPgConnection>>;

struct TestDb {
    pool: DbPool,
}

impl TestDb {
    async fn new() -> Self {
        let manager = AsyncDieselConnectionManager::<AsyncPgConnection>::new(database_url());
        let pool = Pool::builder(manager)
            .max_size(4)
            .build()
            .expect("failed to create test db pool");
        Self { pool }
    }

    fn pool(&self) -> &DbPool {
        &self.pool
    }
}

fn database_url() -> String {
    std::env::var("DATABASE_URL_TEST")
        .unwrap_or_else(|_| "postgres://postgres:gil123@localhost:5432/test_db".to_string())
}

fn redis_pool() -> deadpool_redis::Pool {
    let redis_url =
        std::env::var("REDIS_URL_TEST").unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string());
    let mut config = RedisConfig::from_url(&redis_url);
    config.pool = Some(deadpool_redis::PoolConfig::new(5));
    config
        .create_pool(Some(Runtime::Tokio1))
        .expect("failed to create test redis pool")
}

async fn json_response(response: ServiceResponse) -> (StatusCode, Value) {
    let status = response.status();
    let bytes = to_bytes(response.into_body())
        .await
        .expect("response body bytes");
    let json = serde_json::from_slice::<Value>(&bytes).expect("response body is valid json");
    (status, json)
}

async fn create_unit(pool: &DbPool, tag: &str, status: UnitStatus) -> Unit {
    let mut conn = pool.get().await.expect("db connection");
    let unit = NewUnit {
        name: format!("Unit {tag}"),
        city: "Fortaleza".to_string(),
        state: "CE".to_string(),
        status,
    };
    diesel::insert_into(backend::db::schema::units::table)
        .values(&unit)
        .returning(Unit::as_returning())
        .get_result(&mut *conn)
        .await
        .expect("insert unit")
}

async fn create_category(pool: &DbPool, tag: &str) -> Category {
    let mut conn = pool.get().await.expect("db connection");
    let category = NewCategory {
        slug: format!("category-{tag}"),
        name: format!("Category {tag}"),
    };
    diesel::insert_into(backend::db::schema::categories::table)
        .values(&category)
        .returning(Category::as_returning())
        .get_result(&mut *conn)
        .await
        .expect("insert category")
}

// Fixture constructor: the positional fields mirror the products table and
// the numeric types differ, so swapping price, discount and stock is a
// compile error. A spec struct would add noise at every call site.
#[allow(clippy::too_many_arguments)]
async fn create_product(
    pool: &DbPool,
    unit_id: Uuid,
    category_id: Uuid,
    name: &str,
    market_price_cents: i64,
    discount_percent: i16,
    stock_quantity: i32,
    status: ProductStatus,
) -> Product {
    let mut conn = pool.get().await.expect("db connection");
    let product = NewProduct {
        unit_id,
        category_id,
        supplier_id: None,
        name: name.to_string(),
        description: None,
        unit_of_measure: UnitOfMeasure::Unit,
        market_price_cents,
        cost_price_cents: None,
        discount_percent,
        barcode: None,
        brand: None,
        expires_on: None,
        stock_quantity,
        min_stock_quantity: 1,
        status,
    };
    diesel::insert_into(backend::db::schema::products::table)
        .values(&product)
        .returning(Product::as_returning())
        .get_result(&mut *conn)
        .await
        .expect("insert product")
}

/// Removes every product of the unit, the given categories and the unit.
/// Products are deleted first because of the foreign keys.
async fn cleanup(pool: &DbPool, unit_id: Uuid, category_ids: &[Uuid]) {
    let mut conn = pool.get().await.expect("db connection");
    diesel::delete(
        backend::db::schema::products::table
            .filter(backend::db::schema::products::unit_id.eq(unit_id)),
    )
    .execute(&mut *conn)
    .await
    .expect("delete fixture products");

    diesel::delete(
        backend::db::schema::categories::table
            .filter(backend::db::schema::categories::id.eq_any(category_ids)),
    )
    .execute(&mut *conn)
    .await
    .expect("delete fixture categories");

    diesel::delete(backend::db::schema::units::table.find(unit_id))
        .execute(&mut *conn)
        .await
        .expect("delete fixture unit");
}

macro_rules! catalog_app {
    ($db:expr) => {{
        let config = Arc::new(test_config());
        let redis = redis_pool();
        let container = web::Data::new(AppContainer::new(
            $db.pool().clone(),
            redis,
            (*config).clone(),
        ));

        test::init_service(
            App::new()
                .app_data(container)
                .service(web::scope("/api/v1").configure(portal_catalog_controller::config)),
        )
        .await
    }};
}

#[actix_web::test]
async fn units_endpoint_is_public_and_hides_inactive_units() {
    let db = TestDb::new().await;
    let tag = &Uuid::new_v4().to_string()[..8];
    let active_unit = create_unit(db.pool(), tag, UnitStatus::Active).await;
    let inactive_unit = create_unit(db.pool(), tag, UnitStatus::Inactive).await;
    let app = catalog_app!(&db);

    let request = test::TestRequest::get()
        .uri("/api/v1/portal/catalog/units")
        .to_request();
    let (status, body) = json_response(test::call_service(&app, request).await).await;

    assert_eq!(status, StatusCode::OK);
    let units = body.as_array().expect("units array");
    assert!(
        units
            .iter()
            .any(|unit| unit["id"] == active_unit.id.to_string()),
        "the active unit is listed"
    );
    assert!(
        !units
            .iter()
            .any(|unit| unit["id"] == inactive_unit.id.to_string()),
        "an inactive unit is hidden from the public catalog"
    );

    let mut conn = db.pool().get().await.expect("db connection");
    diesel::delete(backend::db::schema::units::table.find(active_unit.id))
        .execute(&mut *conn)
        .await
        .expect("cleanup active unit");
    diesel::delete(backend::db::schema::units::table.find(inactive_unit.id))
        .execute(&mut *conn)
        .await
        .expect("cleanup inactive unit");
}

#[actix_web::test]
async fn categories_endpoint_lists_categories() {
    let db = TestDb::new().await;
    let tag = &Uuid::new_v4().to_string()[..8];
    let category = create_category(db.pool(), tag).await;
    let app = catalog_app!(&db);

    let request = test::TestRequest::get()
        .uri("/api/v1/portal/catalog/categories")
        .to_request();
    let (status, body) = json_response(test::call_service(&app, request).await).await;

    assert_eq!(status, StatusCode::OK);
    let categories = body.as_array().expect("categories array");
    assert!(
        categories.iter().any(|item| item["slug"] == category.slug),
        "the created category is listed"
    );

    let mut conn = db.pool().get().await.expect("db connection");
    diesel::delete(backend::db::schema::categories::table.find(category.id))
        .execute(&mut *conn)
        .await
        .expect("cleanup category");
}

#[actix_web::test]
async fn products_list_returns_only_active_products_with_a_safe_dto() {
    let db = TestDb::new().await;
    let tag = &Uuid::new_v4().to_string()[..8];
    let unit = create_unit(db.pool(), tag, UnitStatus::Active).await;
    let category = create_category(db.pool(), tag).await;
    let in_stock = create_product(
        db.pool(),
        unit.id,
        category.id,
        &format!("Arroz {tag}"),
        1000,
        20,
        5,
        ProductStatus::Active,
    )
    .await;
    let out_of_stock = create_product(
        db.pool(),
        unit.id,
        category.id,
        &format!("Feijao {tag}"),
        800,
        15,
        0,
        ProductStatus::Active,
    )
    .await;
    let inactive = create_product(
        db.pool(),
        unit.id,
        category.id,
        &format!("Oleo {tag}"),
        500,
        15,
        3,
        ProductStatus::Inactive,
    )
    .await;
    let app = catalog_app!(&db);

    let uri = format!("/api/v1/portal/catalog/products?unit_id={}", unit.id);
    let request = test::TestRequest::get().uri(&uri).to_request();
    let (status, body) = json_response(test::call_service(&app, request).await).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body["pagination"]["total"], 2,
        "only the two active products count"
    );
    let items = body["data"].as_array().expect("data array");
    assert_eq!(items.len(), 2);

    let arroz = items
        .iter()
        .find(|item| item["id"] == in_stock.id.to_string())
        .expect("the in-stock product is present");
    assert_eq!(arroz["name"], in_stock.name);
    assert_eq!(arroz["market_price_cents"], 1000);
    assert_eq!(arroz["member_price_cents"], 800);
    assert_eq!(arroz["discount_percent"], 20);
    assert_eq!(arroz["available"], true);
    assert!(
        arroz.get("supplier_id").is_none(),
        "supplier id is internal"
    );
    assert!(
        arroz.get("min_stock_quantity").is_none(),
        "minimum stock is internal"
    );
    assert!(
        arroz.get("stock_quantity").is_none(),
        "exact stock quantity is internal"
    );

    let feijao = items
        .iter()
        .find(|item| item["id"] == out_of_stock.id.to_string())
        .expect("the out-of-stock product is present");
    assert_eq!(feijao["available"], false);

    assert!(
        !items
            .iter()
            .any(|item| item["id"] == inactive.id.to_string()),
        "inactive products are hidden"
    );

    cleanup(db.pool(), unit.id, &[category.id]).await;
}

#[actix_web::test]
async fn products_list_filters_by_category_and_name_fragment() {
    let db = TestDb::new().await;
    let tag = &Uuid::new_v4().to_string()[..8];
    let unit = create_unit(db.pool(), tag, UnitStatus::Active).await;
    let category_a = create_category(db.pool(), &format!("{tag}-a")).await;
    let category_b = create_category(db.pool(), &format!("{tag}-b")).await;
    let arroz = create_product(
        db.pool(),
        unit.id,
        category_a.id,
        &format!("Arroz Integral {tag}"),
        1000,
        20,
        4,
        ProductStatus::Active,
    )
    .await;
    create_product(
        db.pool(),
        unit.id,
        category_b.id,
        &format!("Feijao Carioca {tag}"),
        900,
        15,
        4,
        ProductStatus::Active,
    )
    .await;
    let app = catalog_app!(&db);

    let category_uri = format!(
        "/api/v1/portal/catalog/products?unit_id={}&category_id={}",
        unit.id, category_a.id
    );
    let request = test::TestRequest::get().uri(&category_uri).to_request();
    let (status, body) = json_response(test::call_service(&app, request).await).await;
    assert_eq!(status, StatusCode::OK);
    let items = body["data"].as_array().expect("data array");
    assert_eq!(items.len(), 1, "the category filter returns one product");
    assert_eq!(items[0]["id"], arroz.id.to_string());
    assert_eq!(body["pagination"]["total"], 1);

    let search_uri = format!(
        "/api/v1/portal/catalog/products?unit_id={}&search=Arroz%20Integral%20{}",
        unit.id, tag
    );
    let request = test::TestRequest::get().uri(&search_uri).to_request();
    let (status, body) = json_response(test::call_service(&app, request).await).await;
    assert_eq!(status, StatusCode::OK);
    let items = body["data"].as_array().expect("data array");
    assert_eq!(
        items.len(),
        1,
        "the name search returns the matching product"
    );
    assert_eq!(items[0]["id"], arroz.id.to_string());

    cleanup(db.pool(), unit.id, &[category_a.id, category_b.id]).await;
}

#[actix_web::test]
async fn products_list_paginates_with_total_pages() {
    let db = TestDb::new().await;
    let tag = &Uuid::new_v4().to_string()[..8];
    let unit = create_unit(db.pool(), tag, UnitStatus::Active).await;
    let category = create_category(db.pool(), tag).await;
    for index in 0..3 {
        create_product(
            db.pool(),
            unit.id,
            category.id,
            &format!("Produto {index} {tag}"),
            1000,
            20,
            2,
            ProductStatus::Active,
        )
        .await;
    }
    let app = catalog_app!(&db);

    let first_page_uri = format!(
        "/api/v1/portal/catalog/products?unit_id={}&page=1&per_page=2",
        unit.id
    );
    let request = test::TestRequest::get().uri(&first_page_uri).to_request();
    let (status, body) = json_response(test::call_service(&app, request).await).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"].as_array().expect("data").len(), 2);
    assert_eq!(body["pagination"]["total"], 3);
    assert_eq!(body["pagination"]["total_pages"], 2);
    assert_eq!(body["pagination"]["has_next"], true);
    assert_eq!(body["pagination"]["has_prev"], false);

    let second_page_uri = format!(
        "/api/v1/portal/catalog/products?unit_id={}&page=2&per_page=2",
        unit.id
    );
    let request = test::TestRequest::get().uri(&second_page_uri).to_request();
    let (status, body) = json_response(test::call_service(&app, request).await).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"].as_array().expect("data").len(), 1);
    assert_eq!(body["pagination"]["has_prev"], true);

    cleanup(db.pool(), unit.id, &[category.id]).await;
}

#[actix_web::test]
async fn product_detail_returns_active_and_404_for_inactive_or_missing() {
    let db = TestDb::new().await;
    let tag = &Uuid::new_v4().to_string()[..8];
    let unit = create_unit(db.pool(), tag, UnitStatus::Active).await;
    let category = create_category(db.pool(), tag).await;
    let active = create_product(
        db.pool(),
        unit.id,
        category.id,
        &format!("Cafe {tag}"),
        1200,
        25,
        7,
        ProductStatus::Active,
    )
    .await;
    let inactive = create_product(
        db.pool(),
        unit.id,
        category.id,
        &format!("Cafe Antigo {tag}"),
        1200,
        25,
        7,
        ProductStatus::Inactive,
    )
    .await;
    let app = catalog_app!(&db);

    let active_uri = format!("/api/v1/portal/catalog/products/{}", active.id);
    let request = test::TestRequest::get().uri(&active_uri).to_request();
    let (status, body) = json_response(test::call_service(&app, request).await).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["id"], active.id.to_string());
    assert_eq!(body["available"], true);
    assert!(body.get("supplier_id").is_none());

    let inactive_uri = format!("/api/v1/portal/catalog/products/{}", inactive.id);
    let request = test::TestRequest::get().uri(&inactive_uri).to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    let missing_uri = format!("/api/v1/portal/catalog/products/{}", Uuid::new_v4());
    let request = test::TestRequest::get().uri(&missing_uri).to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    cleanup(db.pool(), unit.id, &[category.id]).await;
}

#[actix_web::test]
async fn products_list_rejects_an_inactive_or_missing_unit_filter() {
    let db = TestDb::new().await;
    let tag = &Uuid::new_v4().to_string()[..8];
    let active_unit = create_unit(db.pool(), tag, UnitStatus::Active).await;
    let category = create_category(db.pool(), tag).await;
    create_product(
        db.pool(),
        active_unit.id,
        category.id,
        &format!("Arroz {tag}"),
        1000,
        20,
        3,
        ProductStatus::Active,
    )
    .await;
    let inactive_unit = create_unit(db.pool(), tag, UnitStatus::Inactive).await;
    let app = catalog_app!(&db);

    let inactive_uri = format!(
        "/api/v1/portal/catalog/products?unit_id={}",
        inactive_unit.id
    );
    let request = test::TestRequest::get().uri(&inactive_uri).to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(
        response.status(),
        StatusCode::NOT_FOUND,
        "an inactive unit is invisible, so its catalog answers 404"
    );

    let missing_uri = format!("/api/v1/portal/catalog/products?unit_id={}", Uuid::new_v4());
    let request = test::TestRequest::get().uri(&missing_uri).to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    cleanup(db.pool(), active_unit.id, &[category.id]).await;
    cleanup(db.pool(), inactive_unit.id, &[]).await;
}

#[actix_web::test]
async fn product_detail_hides_a_product_belonging_to_an_inactive_unit() {
    let db = TestDb::new().await;
    let tag = &Uuid::new_v4().to_string()[..8];
    let unit = create_unit(db.pool(), tag, UnitStatus::Active).await;
    let category = create_category(db.pool(), tag).await;
    let product = create_product(
        db.pool(),
        unit.id,
        category.id,
        &format!("Cafe {tag}"),
        1200,
        25,
        4,
        ProductStatus::Active,
    )
    .await;

    // Deactivate the unit after the product exists: the product row stays
    // active, but its unit is no longer publicly browsable.
    let mut conn = db.pool().get().await.expect("db connection");
    diesel::update(backend::db::schema::units::table.find(unit.id))
        .set(backend::db::schema::units::status.eq(UnitStatus::Inactive.as_i16()))
        .execute(&mut *conn)
        .await
        .expect("deactivate unit");

    let app = catalog_app!(&db);
    let uri = format!("/api/v1/portal/catalog/products/{}", product.id);
    let request = test::TestRequest::get().uri(&uri).to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    cleanup(db.pool(), unit.id, &[category.id]).await;
}

#[actix_web::test]
async fn default_unit_is_the_oldest_active_and_is_reported_in_the_response() {
    let db = TestDb::new().await;
    let app = catalog_app!(&db);

    // The suite owns its seed: no migration creates units, so a fresh test
    // database would otherwise have none and the default-unit rule could not
    // be observed. Two active units make "oldest active" meaningful; the
    // inactive one must never appear in the public list.
    let older = create_unit(db.pool(), "default-older", UnitStatus::Active).await;
    let newer = create_unit(db.pool(), "default-newer", UnitStatus::Active).await;
    let inactive = create_unit(db.pool(), "default-inactive", UnitStatus::Inactive).await;

    // The units endpoint returns active units newest-first (repository order),
    // so the last element is the oldest active unit the server defaults to.
    let units_request = test::TestRequest::get()
        .uri("/api/v1/portal/catalog/units")
        .to_request();
    let (units_status, units_body) =
        json_response(test::call_service(&app, units_request).await).await;
    assert_eq!(units_status, StatusCode::OK);
    let units = units_body.as_array().expect("units array");
    let returned_ids: Vec<String> = units
        .iter()
        .filter_map(|unit| unit["id"].as_str().map(str::to_string))
        .collect();
    assert!(
        returned_ids.contains(&older.id.to_string()),
        "seeded active unit listed"
    );
    assert!(
        returned_ids.contains(&newer.id.to_string()),
        "seeded active unit listed"
    );
    assert!(
        !returned_ids.contains(&inactive.id.to_string()),
        "the units endpoint never returns an inactive unit"
    );
    // Mirror the server rule: oldest created_at, ties broken by id. The units
    // endpoint order alone cannot decide ties because seeded units can share
    // one transaction timestamp.
    let oldest = units
        .iter()
        .min_by(|a, b| {
            let time_a = a["created_at"].as_str().unwrap_or("");
            let time_b = b["created_at"].as_str().unwrap_or("");
            time_a.cmp(time_b).then_with(|| {
                let id_a = a["id"].as_str().unwrap_or("");
                let id_b = b["id"].as_str().unwrap_or("");
                id_a.cmp(id_b)
            })
        })
        .expect("oldest unit");
    let oldest_id = oldest
        .get("id")
        .and_then(|value| value.as_str())
        .expect("unit id")
        .to_string();

    let products_request = test::TestRequest::get()
        .uri("/api/v1/portal/catalog/products?per_page=50")
        .to_request();
    let (status, body) = json_response(test::call_service(&app, products_request).await).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body["unit_id"].as_str(),
        Some(oldest_id.as_str()),
        "the response reports the resolved default unit"
    );
    for item in body["data"].as_array().expect("data array") {
        assert_eq!(
            item["unit_id"].as_str(),
            Some(oldest_id.as_str()),
            "every product of the default catalog belongs to the resolved unit"
        );
    }

    let mut conn = db.pool().get().await.expect("db connection");
    for unit_id in [older.id, newer.id, inactive.id] {
        diesel::delete(
            backend::db::schema::units::table.filter(backend::db::schema::units::id.eq(unit_id)),
        )
        .execute(&mut *conn)
        .await
        .expect("delete seeded unit");
    }
}
