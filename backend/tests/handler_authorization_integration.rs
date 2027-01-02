//! Integration tests of the handler authorization over the grants driven
//! ability.
//!
//! The stack is the production one: the `JwtAuth` middleware loads the grants
//! of the subject from the database, builds the ability from them and
//! attaches it to the request; the handlers authorize against that ability.
//!
//! Prerequisites:
//! - Postgres running at DATABASE_URL_TEST
//! - Redis running at REDIS_URL_TEST
//! - Migrations applied: `diesel migration run --database-url $DATABASE_URL_TEST`

use std::sync::Arc;

use actix_web::http::StatusCode;
use actix_web::{App, test, web};
use deadpool::managed::Pool;
use deadpool_redis::{Config as RedisConfig, Runtime};
use diesel::Connection;
use diesel_async::pooled_connection::AsyncDieselConnectionManager;
use diesel_async::{AsyncPgConnection, RunQueryDsl};
use uuid::Uuid;

use backend::config::test_config::test_config;
use backend::controllers::{
    audit_logs_controller, roles_controller, upload_controller, users_controller,
};
use backend::db::schema::{roles, users, users_roles};
use backend::middleware::auth::{JwtAuth, JwtAuthConfig, create_token};
use backend::repositories::AppContainer;
use backend::services::rbac_catalog_service;
use diesel::prelude::*;

/// Serializes the shared catalog seed across the parallel tests.
static CATALOG_SEED_MUTEX: std::sync::Mutex<()> = std::sync::Mutex::new(());

struct TestDb {
    pool: Pool<AsyncDieselConnectionManager<AsyncPgConnection>>,
}

impl TestDb {
    async fn new() -> Self {
        let database_url = std::env::var("DATABASE_URL_TEST")
            .unwrap_or_else(|_| "postgres://postgres:postgres@localhost:5432/test_db".to_string());

        let manager = AsyncDieselConnectionManager::<AsyncPgConnection>::new(database_url);
        let pool = Pool::builder(manager)
            .max_size(4)
            .build()
            .expect("Failed to create pool");
        Self { pool }
    }

    fn pool(&self) -> &Pool<AsyncDieselConnectionManager<AsyncPgConnection>> {
        &self.pool
    }
}

fn redis_pool() -> deadpool_redis::Pool {
    let redis_url =
        std::env::var("REDIS_URL_TEST").unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string());
    let mut cfg = RedisConfig::from_url(&redis_url);
    cfg.pool = Some(deadpool_redis::PoolConfig::new(5));
    cfg.create_pool(Some(Runtime::Tokio1))
        .expect("Failed to create Redis pool")
}

/// Seeds the canonical catalog (idempotent, serialized against other tests).
fn seed_catalog() {
    let _guard = CATALOG_SEED_MUTEX
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let database_url = std::env::var("DATABASE_URL_TEST")
        .unwrap_or_else(|_| "postgres://postgres:postgres@localhost:5432/test_db".to_string());
    let mut conn = diesel::PgConnection::establish(&database_url)
        .expect("Failed to connect for the catalog seed");
    rbac_catalog_service::ensure_canonical_catalog(&mut conn).expect("catalog seed run failed");
}

/// Creates a subject and assigns the given canonical roles to it.
async fn subject_with_roles(db: &TestDb, roles: &[&str]) -> Uuid {
    let mut conn = db.pool().get().await.expect("Failed to get connection");

    // The email is protected with the real security service: the admin list
    // decrypts it, so a fake payload would fail the read.
    let config = test_config();
    let security = backend::security::SecurityService::from_config(&config)
        .expect("failed to build the security service");
    let email = format!("{}@example.com", Uuid::new_v4());
    let protected_email = security
        .protect_email(&email)
        .expect("email protection failed");

    let user_id: Uuid = diesel::insert_into(users::table)
        .values((
            users::email_blind_index.eq(&protected_email.blind_index),
            users::email_encrypted.eq(&protected_email.encrypted),
            users::encryption_key_version.eq(protected_email.key_version),
            users::encrypted_password.eq("fixture-password-hash"),
            users::confirmed_at.eq(Some(time::OffsetDateTime::now_utc())),
        ))
        .returning(users::id)
        .get_result(&mut *conn)
        .await
        .expect("user insert failed");

    for role_name in roles {
        let role_id: Uuid = roles::table
            .select(roles::id)
            .filter(roles::name.eq(*role_name))
            .filter(roles::resource_type.is_null())
            .first(&mut *conn)
            .await
            .expect("canonical role lookup failed");
        diesel::insert_into(users_roles::table)
            .values((
                users_roles::user_id.eq(user_id),
                users_roles::role_id.eq(role_id),
            ))
            .execute(&mut *conn)
            .await
            .expect("user role insert failed");
    }

    user_id
}

/// Creates a dedicated role holding a deny link, so the deny wins over the
/// allow links of the other roles of the subject without touching the
/// canonical roles shared with the other tests.
async fn role_with_deny_link(db: &TestDb, code: &str) -> String {
    let mut conn = db.pool().get().await.expect("Failed to get connection");
    let role_name = format!("deny-probe-{}", Uuid::new_v4());

    diesel::sql_query(
        "INSERT INTO roles (id, name, resource_type, resource_id, created_at, updated_at) \
         VALUES (gen_random_uuid(), $1, NULL, NULL, NOW(), NOW())",
    )
    .bind::<diesel::sql_types::Text, _>(&role_name)
    .execute(&mut *conn)
    .await
    .expect("role insert failed");

    diesel::sql_query(
        "INSERT INTO roles_permissions (role_id, permission_id, effect, created_at) \
         SELECT r.id, p.id, 1, NOW() FROM roles r JOIN permissions p ON p.code = $2 \
         WHERE r.name = $1",
    )
    .bind::<diesel::sql_types::Text, _>(&role_name)
    .bind::<diesel::sql_types::Text, _>(code)
    .execute(&mut *conn)
    .await
    .expect("deny link insert failed");

    role_name
}

/// The production admin stack, backed by the test database.
macro_rules! admin_app {
    ($db:expr) => {{
        let config = Arc::new(test_config());
        let redis = redis_pool();

        let container = web::Data::new(AppContainer::new(
            $db.pool().clone(),
            redis,
            (*config).clone(),
        ));

        test::init_service(
            App::new().app_data(container).service(
                web::scope("/admin")
                    .wrap(JwtAuth::new(JwtAuthConfig::new(vec![])))
                    .configure(users_controller::config)
                    .configure(roles_controller::config)
                    .configure(audit_logs_controller::config)
                    .configure(upload_controller::config),
            ),
        )
        .await
    }};
}

/// A bearer token for the subject.
fn bearer(config: &backend::config::AppConfig, subject: Uuid) -> String {
    create_token(
        subject,
        Uuid::new_v4(),
        1,
        &config.jwt_secret,
        3600,
        &config.jwt_audience,
    )
    .expect("failed to mint the test token")
}

#[actix_web::test]
async fn admin_with_read_grants_lists_users() {
    seed_catalog();
    let db = TestDb::new().await;
    let subject = subject_with_roles(&db, &["admin"]).await;
    let app = admin_app!(&db);
    let config = test_config();

    let req = test::TestRequest::get()
        .uri("/admin/users")
        .insert_header((
            actix_web::http::header::AUTHORIZATION,
            format!("Bearer {}", bearer(&config, subject)),
        ))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
}

#[actix_web::test]
async fn a_deny_link_refuses_the_create_probe() {
    seed_catalog();
    let db = TestDb::new().await;
    let deny_role = role_with_deny_link(&db, "roles:create").await;
    let subject = subject_with_roles(&db, &["admin", &deny_role]).await;
    let app = admin_app!(&db);
    let config = test_config();

    let req = test::TestRequest::post()
        .uri("/admin/roles")
        .insert_header((
            actix_web::http::header::AUTHORIZATION,
            format!("Bearer {}", bearer(&config, subject)),
        ))
        .set_json(serde_json::json!({
            "name": "new-role",
            "resource_type": null,
            "resource_id": null
        }))
        .to_request();
    let resp = test::call_service(&app, req).await;

    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[actix_web::test]
async fn viewer_lists_users_but_cannot_delete_roles() {
    seed_catalog();
    let db = TestDb::new().await;
    let subject = subject_with_roles(&db, &["viewer"]).await;
    let app = admin_app!(&db);
    let config = test_config();

    let req = test::TestRequest::get()
        .uri("/admin/users")
        .insert_header((
            actix_web::http::header::AUTHORIZATION,
            format!("Bearer {}", bearer(&config, subject)),
        ))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);

    let req = test::TestRequest::delete()
        .uri(format!("/admin/roles/{}", Uuid::new_v4()).as_str())
        .insert_header((
            actix_web::http::header::AUTHORIZATION,
            format!("Bearer {}", bearer(&config, subject)),
        ))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

/// A role whose link on `code` is a DENY scoped to one user instance.
async fn role_denying_user(db: &TestDb, code: &str, resource_id: Uuid) -> String {
    let mut conn = db.pool().get().await.expect("Failed to get connection");
    let role_name = format!("sdeny-{}", &Uuid::new_v4().to_string()[..8]);

    diesel::sql_query(
        "INSERT INTO roles (id, name, resource_type, resource_id, created_at, updated_at) \
         VALUES (gen_random_uuid(), $1, 'user', $2, NOW(), NOW())",
    )
    .bind::<diesel::sql_types::Text, _>(&role_name)
    .bind::<diesel::sql_types::Uuid, _>(resource_id)
    .execute(&mut *conn)
    .await
    .expect("scoped role insert failed");

    diesel::sql_query(
        "INSERT INTO roles_permissions (role_id, permission_id, effect, created_at) \
         SELECT r.id, p.id, 1, NOW() FROM roles r JOIN permissions p ON p.code = $2 \
         WHERE r.name = $1",
    )
    .bind::<diesel::sql_types::Text, _>(&role_name)
    .bind::<diesel::sql_types::Text, _>(code)
    .execute(&mut *conn)
    .await
    .expect("scoped deny link insert failed");

    role_name
}

/// Link a role to a subject by name, scoped roles included.
async fn link_role_by_name(db: &TestDb, user_id: Uuid, role_name: &str) {
    let mut conn = db.pool().get().await.expect("Failed to get connection");
    diesel::sql_query(
        "INSERT INTO users_roles (user_id, role_id) \
         SELECT $1, id FROM roles WHERE name = $2",
    )
    .bind::<diesel::sql_types::Uuid, _>(user_id)
    .bind::<diesel::sql_types::Text, _>(role_name)
    .execute(&mut *conn)
    .await
    .expect("role link insert failed");
}

#[actix_web::test]
async fn a_scoped_deny_rule_refuses_the_roles_of_the_user_it_names() {
    // The class check only sees unscoped rules, so a subject with the
    // collection authority and a deny scoped to one user passes it whatever
    // the target is. The instance check is what honours the scoped deny, and
    // the roles endpoint was the one handler of the pair missing it.
    seed_catalog();
    let db = TestDb::new().await;
    let config = test_config();

    let other = subject_with_roles(&db, &[]).await;
    let subject = subject_with_roles(&db, &["viewer"]).await;
    link_role_by_name(
        &db,
        subject,
        &role_denying_user(&db, "users:read", other).await,
    )
    .await;

    let app = admin_app!(&db);

    // The user the deny names: the instance check refuses.
    let req = test::TestRequest::get()
        .uri(format!("/admin/users/{other}/roles").as_str())
        .insert_header((
            actix_web::http::header::AUTHORIZATION,
            format!("Bearer {}", bearer(&config, subject)),
        ))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(
        resp.status(),
        StatusCode::FORBIDDEN,
        "a deny scoped to a user must refuse that user's roles"
    );

    // Any other user: the collection authority still answers.
    let req = test::TestRequest::get()
        .uri(format!("/admin/users/{subject}/roles").as_str())
        .insert_header((
            actix_web::http::header::AUTHORIZATION,
            format!("Bearer {}", bearer(&config, subject)),
        ))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(
        resp.status(),
        StatusCode::OK,
        "the scoped deny must not leak onto every other user"
    );
}

#[actix_web::test]
async fn manager_cannot_delete_roles() {
    seed_catalog();
    let db = TestDb::new().await;
    let subject = subject_with_roles(&db, &["manager"]).await;
    let app = admin_app!(&db);
    let config = test_config();

    let req = test::TestRequest::delete()
        .uri(format!("/admin/roles/{}", Uuid::new_v4()).as_str())
        .insert_header((
            actix_web::http::header::AUTHORIZATION,
            format!("Bearer {}", bearer(&config, subject)),
        ))
        .to_request();
    let resp = test::call_service(&app, req).await;

    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[actix_web::test]
async fn upload_without_the_create_grant_is_refused() {
    seed_catalog();
    let db = TestDb::new().await;
    let subject = subject_with_roles(&db, &["viewer"]).await;
    let app = admin_app!(&db);
    let config = test_config();

    let req = test::TestRequest::post()
        .uri("/admin/upload")
        .insert_header((
            actix_web::http::header::AUTHORIZATION,
            format!("Bearer {}", bearer(&config, subject)),
        ))
        .to_request();
    let resp = test::call_service(&app, req).await;

    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[actix_web::test]
async fn audit_logs_without_the_read_grant_are_refused() {
    seed_catalog();
    let db = TestDb::new().await;
    let subject = subject_with_roles(&db, &["viewer"]).await;
    let app = admin_app!(&db);
    let config = test_config();

    let req = test::TestRequest::get()
        .uri("/admin/audit-logs")
        .insert_header((
            actix_web::http::header::AUTHORIZATION,
            format!("Bearer {}", bearer(&config, subject)),
        ))
        .to_request();
    let resp = test::call_service(&app, req).await;

    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[actix_web::test]
async fn a_scoped_deny_rule_refuses_assigning_roles_to_the_user_it_names() {
    // The PUT sibling of the scoped-deny read test: the class check alone
    // would let the subject rewrite the protected user's roles.
    seed_catalog();
    let db = TestDb::new().await;
    let config = test_config();

    let other = subject_with_roles(&db, &[]).await;
    let subject = subject_with_roles(&db, &["manager"]).await;
    link_role_by_name(
        &db,
        subject,
        &role_denying_user(&db, "users:update", other).await,
    )
    .await;

    let mut conn = db.pool().get().await.expect("Failed to get connection");
    let manager_id: Uuid = backend::db::schema::roles::table
        .select(backend::db::schema::roles::id)
        .filter(backend::db::schema::roles::name.eq("manager"))
        .filter(backend::db::schema::roles::resource_type.is_null())
        .filter(backend::db::schema::roles::resource_id.is_null())
        .first(&mut *conn)
        .await
        .expect("manager role lookup failed");
    drop(conn);

    let app = admin_app!(&db);

    let req = test::TestRequest::put()
        .uri(format!("/admin/users/{other}/roles").as_str())
        .insert_header((
            actix_web::http::header::AUTHORIZATION,
            format!("Bearer {}", bearer(&config, subject)),
        ))
        .set_json(serde_json::json!({ "role_ids": [manager_id] }))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(
        resp.status(),
        StatusCode::FORBIDDEN,
        "a deny scoped to a user must refuse rewriting that user's roles"
    );

    // Any other user: the collection authority still answers.
    let req = test::TestRequest::put()
        .uri(format!("/admin/users/{subject}/roles").as_str())
        .insert_header((
            actix_web::http::header::AUTHORIZATION,
            format!("Bearer {}", bearer(&config, subject)),
        ))
        .set_json(serde_json::json!({ "role_ids": [manager_id] }))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(
        resp.status(),
        StatusCode::OK,
        "the scoped deny must not leak onto every other user"
    );
}

// ---------------------------------------------------------------------------
// Stock movement and low-stock HTTP wiring (regression for the controller
// that used to insert movement rows without moving the product balance).
// ---------------------------------------------------------------------------

use backend::models::category::NewCategory;
use backend::models::product::{NewProduct, Product, ProductStatus, UnitOfMeasure};
use backend::models::unit::{NewUnit, Unit, UnitStatus};

macro_rules! catalog_admin_app {
    ($db:expr) => {{
        let config = Arc::new(test_config());
        let redis = redis_pool();
        let container = web::Data::new(AppContainer::new(
            $db.pool().clone(),
            redis,
            (*config).clone(),
        ));
        test::init_service(
            App::new().app_data(container).service(
                web::scope("/admin")
                    .wrap(JwtAuth::new(JwtAuthConfig::new(vec![])))
                    .configure(backend::controllers::products_controller::config)
                    .configure(backend::controllers::stock_movements_controller::config)
                    .configure(backend::controllers::supplier_quotes_controller::config)
                    .configure(backend::controllers::orders_controller::config)
                    .configure(backend::controllers::purchase_requests_controller::config),
            ),
        )
        .await
    }};
}

async fn seed_catalog_product(
    db: &TestDb,
    stock_quantity: i32,
    min_stock_quantity: i32,
    status: ProductStatus,
) -> (Uuid, Uuid, Uuid) {
    let mut conn = db.pool().get().await.expect("db connection");

    let unit = diesel::insert_into(backend::db::schema::units::table)
        .values(&NewUnit {
            name: format!("HTTP Stock Unit {}", Uuid::new_v4()),
            city: "Fortaleza".to_string(),
            state: "CE".to_string(),
            status: UnitStatus::Active,
        })
        .returning(Unit::as_returning())
        .get_result(&mut *conn)
        .await
        .expect("unit");

    let category = diesel::insert_into(backend::db::schema::categories::table)
        .values(&NewCategory {
            slug: format!("http-stock-cat-{}", Uuid::new_v4()),
            name: "HTTP Stock Category".to_string(),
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
            name: format!("HTTP Stock Product {}", Uuid::new_v4()),
            description: None,
            unit_of_measure: UnitOfMeasure::Unit,
            market_price_cents: 1000,
            cost_price_cents: None,
            discount_percent: 0,
            barcode: None,
            brand: None,
            expires_on: None,
            stock_quantity,
            min_stock_quantity,
            status,
        })
        .returning(Product::as_returning())
        .get_result(&mut *conn)
        .await
        .expect("product");

    (unit.id, category.id, product.id)
}

async fn cleanup_catalog_product(db: &TestDb, unit_id: Uuid, category_id: Uuid, product_id: Uuid) {
    let mut conn = db.pool().get().await.expect("db connection");
    diesel::delete(
        backend::db::schema::stock_movements::table
            .filter(backend::db::schema::stock_movements::product_id.eq(product_id)),
    )
    .execute(&mut *conn)
    .await
    .expect("delete movements");
    diesel::delete(backend::db::schema::products::table.find(product_id))
        .execute(&mut *conn)
        .await
        .expect("delete product");
    diesel::delete(backend::db::schema::categories::table.find(category_id))
        .execute(&mut *conn)
        .await
        .expect("delete category");
    diesel::delete(backend::db::schema::units::table.find(unit_id))
        .execute(&mut *conn)
        .await
        .expect("delete unit");
}

#[actix_web::test]
async fn stock_movement_endpoint_moves_balance_and_ignores_client_actor() {
    seed_catalog();
    let db = TestDb::new().await;
    let admin = subject_with_roles(&db, &["admin"]).await;
    let (unit_id, category_id, product_id) =
        seed_catalog_product(&db, 10, 5, ProductStatus::Active).await;
    let app = catalog_admin_app!(&db);
    let config = test_config();

    // The body carries a forged created_by: the session subject must win.
    let body = serde_json::json!({
        "product_id": product_id,
        "movement_type": "AdjustmentIn",
        "quantity": 5,
        "reference_note": "http regression",
        "created_by": Uuid::new_v4(),
    });
    let req = test::TestRequest::post()
        .uri("/admin/stock-movements")
        .insert_header((
            actix_web::http::header::AUTHORIZATION,
            format!("Bearer {}", bearer(&config, admin)),
        ))
        .set_json(body)
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::CREATED);

    let bytes = actix_web::body::to_bytes(resp.into_body())
        .await
        .expect("body bytes");
    let json: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(json["stock_quantity"], 15, "the balance must move");
    assert_eq!(json["below_minimum"], false);
    assert_eq!(
        json["movement"]["created_by"].as_str(),
        Some(admin.to_string().as_str()),
        "the actor comes from the session, never from the body"
    );

    // Ground truth from the table: exactly one movement and the new balance.
    let mut conn = db.pool().get().await.expect("db connection");
    let movement_count: i64 = backend::db::schema::stock_movements::table
        .filter(backend::db::schema::stock_movements::product_id.eq(product_id))
        .count()
        .get_result(&mut *conn)
        .await
        .expect("count movements");
    assert_eq!(movement_count, 1);
    let stock: i32 = backend::db::schema::products::table
        .find(product_id)
        .select(backend::db::schema::products::stock_quantity)
        .first(&mut *conn)
        .await
        .expect("stock");
    assert_eq!(stock, 15);

    cleanup_catalog_product(&db, unit_id, category_id, product_id).await;
}

#[actix_web::test]
async fn stock_movement_endpoint_refuses_a_read_only_viewer() {
    seed_catalog();
    let db = TestDb::new().await;
    let viewer = subject_with_roles(&db, &["viewer"]).await;
    let (_unit_id, _category_id, product_id) =
        seed_catalog_product(&db, 10, 5, ProductStatus::Active).await;
    let app = catalog_admin_app!(&db);
    let config = test_config();

    let body = serde_json::json!({
        "product_id": product_id,
        "movement_type": "AdjustmentOut",
        "quantity": 1,
    });
    let req = test::TestRequest::post()
        .uri("/admin/stock-movements")
        .insert_header((
            actix_web::http::header::AUTHORIZATION,
            format!("Bearer {}", bearer(&config, viewer)),
        ))
        .set_json(body)
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[actix_web::test]
async fn low_stock_route_reports_below_minimum_products_without_uuid_capture() {
    seed_catalog();
    let db = TestDb::new().await;
    let admin = subject_with_roles(&db, &["admin"]).await;
    let (unit_id, category_id, low_product_id) =
        seed_catalog_product(&db, 0, 5, ProductStatus::Active).await;
    let app = catalog_admin_app!(&db);
    let config = test_config();

    // If /low-stock were registered after /{id}, actix would parse the
    // segment as a UUID and answer 404 instead of this array.
    let req = test::TestRequest::get()
        .uri("/admin/products/low-stock")
        .insert_header((
            actix_web::http::header::AUTHORIZATION,
            format!("Bearer {}", bearer(&config, admin)),
        ))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);

    let bytes = actix_web::body::to_bytes(resp.into_body())
        .await
        .expect("body bytes");
    let items: Vec<serde_json::Value> = serde_json::from_slice(&bytes).expect("json array");
    assert!(
        items
            .iter()
            .any(|item| item["id"].as_str() == Some(low_product_id.to_string().as_str())),
        "the below-minimum product must appear in the report"
    );

    cleanup_catalog_product(&db, unit_id, category_id, low_product_id).await;
}

// ---------------------------------------------------------------------------
// Supplier quote aggregate detail.
// ---------------------------------------------------------------------------

mod quote_detail_fixture {
    use super::*;
    use backend::models::product::{NewProduct, Product, ProductStatus, UnitOfMeasure};
    use backend::models::purchase_request::{NewPurchaseRequest, PurchaseRequestStatus};
    use backend::models::purchase_request_item::NewPurchaseRequestItem;
    use backend::models::supplier::{NewSupplier, Supplier, SupplierStatus};
    use backend::models::supplier_quote::{NewSupplierQuote, SupplierQuoteStatus};
    use backend::models::supplier_quote_item::NewSupplierQuoteItem;
    use time::macros::date;

    pub const SUPPLIER_NAME: &str = "HTTP Quote Supplier";
    pub const QUOTED_PRODUCT: &str = "Quoted Product";
    pub const UNPRICED_PRODUCT: &str = "Unpriced Product";
    pub const REQUESTED_QUANTITY: i32 = 20;
    pub const UNIT_PRICE_CENTS: i64 = 2400;
    pub const REQUESTER_NAME: &str = "Quote Requester";

    pub struct QuoteDetailFixture {
        pub created_by: Uuid,
        pub supplier_id: Uuid,
        pub quote_id: Uuid,
        pub purchase_request_id: Uuid,
        pub unit_id: Uuid,
        pub category_id: Uuid,
        pub product_ids: Vec<Uuid>,
    }

    pub async fn seed(db: &TestDb, created_by: Uuid) -> QuoteDetailFixture {
        let mut conn = db.pool().get().await.expect("db connection");

        let unit = diesel::insert_into(backend::db::schema::units::table)
            .values(&NewUnit {
                name: format!("HTTP Quote Unit {}", Uuid::new_v4()),
                city: "Fortaleza".to_string(),
                state: "CE".to_string(),
                status: UnitStatus::Active,
            })
            .returning(Unit::as_returning())
            .get_result(&mut *conn)
            .await
            .expect("unit");

        let category = diesel::insert_into(backend::db::schema::categories::table)
            .values(&NewCategory {
                slug: format!("http-quote-cat-{}", Uuid::new_v4()),
                name: "HTTP Quote Category".to_string(),
            })
            .returning(backend::models::category::Category::as_returning())
            .get_result(&mut *conn)
            .await
            .expect("category");

        let supplier = diesel::insert_into(backend::db::schema::suppliers::table)
            .values(&NewSupplier {
                name: SUPPLIER_NAME.to_string(),
                document: Some(
                    Uuid::new_v4()
                        .simple()
                        .to_string()
                        .chars()
                        .take(14)
                        .collect(),
                ),
                contact_email: Some("quote.supplier@example.com".to_string()),
                contact_phone: Some("85999990000".to_string()),
                status: SupplierStatus::Active,
            })
            .returning(Supplier::as_returning())
            .get_result(&mut *conn)
            .await
            .expect("supplier");

        let mut product_ids = Vec::new();
        for name in [QUOTED_PRODUCT, UNPRICED_PRODUCT] {
            let product = diesel::insert_into(backend::db::schema::products::table)
                .values(&NewProduct {
                    unit_id: unit.id,
                    category_id: category.id,
                    supplier_id: Some(supplier.id),
                    name: name.to_string(),
                    description: None,
                    unit_of_measure: UnitOfMeasure::Unit,
                    market_price_cents: 3000,
                    cost_price_cents: None,
                    discount_percent: 0,
                    barcode: None,
                    brand: None,
                    expires_on: None,
                    stock_quantity: 0,
                    min_stock_quantity: 0,
                    status: ProductStatus::Active,
                })
                .returning(Product::as_returning())
                .get_result(&mut *conn)
                .await
                .expect("product");
            product_ids.push(product.id);
        }

        diesel::insert_into(backend::db::schema::profiles::table)
            .values(backend::models::profile::NewProfile {
                full_name: Some(REQUESTER_NAME.to_string()),
                ..backend::models::profile::NewProfile::for_user(created_by, 1)
            })
            .execute(&mut *conn)
            .await
            .expect("requester profile");

        let purchase_request = diesel::insert_into(backend::db::schema::purchase_requests::table)
            .values(&NewPurchaseRequest {
                created_by,
                status: PurchaseRequestStatus::Quoting,
            })
            .returning(backend::models::purchase_request::PurchaseRequest::as_returning())
            .get_result(&mut *conn)
            .await
            .expect("purchase request");

        let mut request_item_ids = Vec::new();
        for product_id in &product_ids {
            let item = diesel::insert_into(backend::db::schema::purchase_request_items::table)
                .values(&NewPurchaseRequestItem {
                    purchase_request_id: purchase_request.id,
                    product_id: *product_id,
                    quantity: REQUESTED_QUANTITY,
                })
                .returning(
                    backend::models::purchase_request_item::PurchaseRequestItem::as_returning(),
                )
                .get_result(&mut *conn)
                .await
                .expect("purchase request item");
            request_item_ids.push(item.id);
        }

        let quote = diesel::insert_into(backend::db::schema::supplier_quotes::table)
            .values(&NewSupplierQuote {
                purchase_request_id: purchase_request.id,
                supplier_id: supplier.id,
                status: SupplierQuoteStatus::Received,
                valid_until: Some(date!(2027 - 12 - 31)),
            })
            .returning(backend::models::supplier_quote::SupplierQuote::as_returning())
            .get_result(&mut *conn)
            .await
            .expect("supplier quote");

        diesel::insert_into(backend::db::schema::supplier_quote_items::table)
            .values(&NewSupplierQuoteItem {
                quote_id: quote.id,
                purchase_request_item_id: request_item_ids[0],
                unit_price_cents: UNIT_PRICE_CENTS,
            })
            .returning(backend::models::supplier_quote_item::SupplierQuoteItem::as_returning())
            .get_result(&mut *conn)
            .await
            .expect("supplier quote item");

        QuoteDetailFixture {
            created_by,
            supplier_id: supplier.id,
            quote_id: quote.id,
            purchase_request_id: purchase_request.id,
            unit_id: unit.id,
            category_id: category.id,
            product_ids,
        }
    }

    pub async fn cleanup(db: &TestDb, fixture: &QuoteDetailFixture) {
        let mut conn = db.pool().get().await.expect("db connection");
        diesel::delete(
            backend::db::schema::supplier_quote_items::table
                .filter(backend::db::schema::supplier_quote_items::quote_id.eq(fixture.quote_id)),
        )
        .execute(&mut *conn)
        .await
        .expect("delete quote items");
        diesel::delete(backend::db::schema::supplier_quotes::table.find(fixture.quote_id))
            .execute(&mut *conn)
            .await
            .expect("delete quote");
        diesel::delete(
            backend::db::schema::purchase_request_items::table.filter(
                backend::db::schema::purchase_request_items::purchase_request_id
                    .eq(fixture.purchase_request_id),
            ),
        )
        .execute(&mut *conn)
        .await
        .expect("delete purchase request items");
        diesel::delete(
            backend::db::schema::purchase_requests::table.find(fixture.purchase_request_id),
        )
        .execute(&mut *conn)
        .await
        .expect("delete purchase request");
        diesel::delete(
            backend::db::schema::products::table
                .filter(backend::db::schema::products::id.eq_any(&fixture.product_ids)),
        )
        .execute(&mut *conn)
        .await
        .expect("delete products");
        diesel::delete(backend::db::schema::categories::table.find(fixture.category_id))
            .execute(&mut *conn)
            .await
            .expect("delete category");
        diesel::delete(backend::db::schema::units::table.find(fixture.unit_id))
            .execute(&mut *conn)
            .await
            .expect("delete unit");
        diesel::delete(backend::db::schema::suppliers::table.find(fixture.supplier_id))
            .execute(&mut *conn)
            .await
            .expect("delete supplier");
        diesel::delete(
            backend::db::schema::profiles::table
                .filter(backend::db::schema::profiles::user_id.eq(fixture.created_by)),
        )
        .execute(&mut *conn)
        .await
        .expect("delete requester profile");
    }
}

#[actix_web::test]
async fn supplier_quote_detail_aggregates_supplier_request_and_enriched_items() {
    seed_catalog();
    let db = TestDb::new().await;
    let manager = subject_with_roles(&db, &["manager"]).await;
    let fixture = quote_detail_fixture::seed(&db, manager).await;
    let app = catalog_admin_app!(&db);
    let config = test_config();

    let req = test::TestRequest::get()
        .uri(&format!(
            "/admin/supplier-quotes/{}/detail",
            fixture.quote_id
        ))
        .insert_header((
            actix_web::http::header::AUTHORIZATION,
            format!("Bearer {}", bearer(&config, manager)),
        ))
        .to_request();
    let resp = test::call_service(&app, req).await;
    let status = resp.status();
    let bytes = actix_web::body::to_bytes(resp.into_body())
        .await
        .expect("body bytes");
    quote_detail_fixture::cleanup(&db, &fixture).await;
    assert_eq!(
        status,
        StatusCode::OK,
        "the manager reads the aggregate by its parent quote authority"
    );

    let json: serde_json::Value = serde_json::from_slice(&bytes).expect("json");

    assert_eq!(json["quote"]["id"], fixture.quote_id.to_string());
    assert_eq!(json["quote"]["status"], "Received");
    assert_eq!(json["quote"]["valid_until"], "2027-12-31");
    assert_eq!(json["supplier"]["id"], fixture.supplier_id.to_string());
    assert_eq!(
        json["supplier"]["name"],
        quote_detail_fixture::SUPPLIER_NAME
    );
    assert_eq!(
        json["supplier"]["contact_email"],
        "quote.supplier@example.com"
    );
    assert_eq!(
        json["purchase_request"]["id"],
        fixture.purchase_request_id.to_string()
    );
    assert_eq!(json["purchase_request"]["status"], "Quoting");
    assert_eq!(json["requester_name"], quote_detail_fixture::REQUESTER_NAME);
    assert_eq!(
        json["quoted_total_cents"],
        quote_detail_fixture::REQUESTED_QUANTITY as i64 * quote_detail_fixture::UNIT_PRICE_CENTS
    );

    let items = json["items"].as_array().expect("items array");
    assert_eq!(items.len(), 2);
    let quoted = items
        .iter()
        .find(|item| item["product_name"] == quote_detail_fixture::QUOTED_PRODUCT)
        .expect("quoted item");
    assert_eq!(
        quoted["requested_quantity"],
        quote_detail_fixture::REQUESTED_QUANTITY
    );
    assert_eq!(
        quoted["unit_price_cents"],
        quote_detail_fixture::UNIT_PRICE_CENTS
    );
    assert_eq!(
        quoted["line_total_cents"],
        quote_detail_fixture::REQUESTED_QUANTITY as i64 * quote_detail_fixture::UNIT_PRICE_CENTS
    );
    assert!(quoted["quote_item_id"].is_string());

    let unpriced = items
        .iter()
        .find(|item| item["product_name"] == quote_detail_fixture::UNPRICED_PRODUCT)
        .expect("unpriced item");
    assert_eq!(
        unpriced["requested_quantity"],
        quote_detail_fixture::REQUESTED_QUANTITY
    );
    assert!(unpriced["quote_item_id"].is_null());
    assert!(unpriced["unit_price_cents"].is_null());
    assert!(unpriced["line_total_cents"].is_null());
}

#[actix_web::test]
async fn supplier_quote_detail_requires_quote_read_and_reports_missing() {
    seed_catalog();
    let db = TestDb::new().await;
    let viewer = subject_with_roles(&db, &["viewer"]).await;
    let app = catalog_admin_app!(&db);
    let config = test_config();

    let req = test::TestRequest::get()
        .uri(&format!("/admin/supplier-quotes/{}/detail", Uuid::new_v4()))
        .insert_header((
            actix_web::http::header::AUTHORIZATION,
            format!("Bearer {}", bearer(&config, viewer)),
        ))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    let manager = subject_with_roles(&db, &["manager"]).await;
    let req = test::TestRequest::get()
        .uri(&format!("/admin/supplier-quotes/{}/detail", Uuid::new_v4()))
        .insert_header((
            actix_web::http::header::AUTHORIZATION,
            format!("Bearer {}", bearer(&config, manager)),
        ))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

// ---------------------------------------------------------------------------
// Order aggregate detail.
// ---------------------------------------------------------------------------

mod order_detail_fixture {
    use super::*;
    use backend::models::member::{Member, MemberStatus, NewMember};
    use backend::models::order::{NewOrder, Order, OrderPaymentMethod, OrderStatus};
    use backend::models::order_item::NewOrderItem;
    use backend::models::profile::NewProfile;
    use time::macros::date;

    pub const MEMBER_NAME: &str = "Order Member";
    pub const PRODUCT_NAME: &str = "Order Product";
    pub const QUANTITY: i32 = 4;
    pub const UNIT_PRICE_CENTS: i64 = 1200;

    pub struct OrderDetailFixture {
        pub order_id: Uuid,
        pub member_id: Uuid,
        pub unit_id: Uuid,
        pub category_id: Uuid,
        pub product_id: Uuid,
        pub actor_id: Uuid,
    }

    pub async fn seed(db: &TestDb, actor: Uuid) -> OrderDetailFixture {
        let mut conn = db.pool().get().await.expect("db connection");

        let unit = diesel::insert_into(backend::db::schema::units::table)
            .values(&NewUnit {
                name: format!("HTTP Order Unit {}", Uuid::new_v4()),
                city: "Fortaleza".to_string(),
                state: "CE".to_string(),
                status: UnitStatus::Active,
            })
            .returning(Unit::as_returning())
            .get_result(&mut *conn)
            .await
            .expect("unit");

        let category = diesel::insert_into(backend::db::schema::categories::table)
            .values(&NewCategory {
                slug: format!("http-order-cat-{}", Uuid::new_v4()),
                name: "HTTP Order Category".to_string(),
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
                name: PRODUCT_NAME.to_string(),
                description: None,
                unit_of_measure: UnitOfMeasure::Unit,
                market_price_cents: UNIT_PRICE_CENTS,
                cost_price_cents: None,
                discount_percent: 0,
                barcode: None,
                brand: None,
                expires_on: None,
                stock_quantity: 0,
                min_stock_quantity: 0,
                status: ProductStatus::Active,
            })
            .returning(Product::as_returning())
            .get_result(&mut *conn)
            .await
            .expect("product");

        let member = diesel::insert_into(backend::db::schema::members::table)
            .values(&NewMember {
                user_id: actor,
                unit_id: unit.id,
                membership_number: format!("ORD-{}", Uuid::new_v4().simple()),
                status: MemberStatus::Active,
                joined_at: Some(date!(2026 - 01 - 15)),
            })
            .returning(Member::as_returning())
            .get_result(&mut *conn)
            .await
            .expect("member");

        let pickup_code = Uuid::new_v4()
            .simple()
            .to_string()
            .chars()
            .take(8)
            .collect::<String>()
            .to_uppercase();

        let order = diesel::insert_into(backend::db::schema::orders::table)
            .values(&NewOrder {
                member_id: member.id,
                unit_id: unit.id,
                status: OrderStatus::Open,
                payment_method: OrderPaymentMethod::MutualCredit,
                pickup_code,
            })
            .returning(Order::as_returning())
            .get_result(&mut *conn)
            .await
            .expect("order");

        let total_cents = i64::from(QUANTITY) * UNIT_PRICE_CENTS;
        diesel::update(backend::db::schema::orders::table.find(order.id))
            .set(backend::db::schema::orders::total_amount_cents.eq(total_cents))
            .execute(&mut *conn)
            .await
            .expect("order total");

        diesel::insert_into(backend::db::schema::order_items::table)
            .values(&NewOrderItem {
                order_id: order.id,
                product_id: product.id,
                quantity: QUANTITY,
                unit_price_cents: UNIT_PRICE_CENTS,
            })
            .execute(&mut *conn)
            .await
            .expect("order item");

        diesel::insert_into(backend::db::schema::profiles::table)
            .values(NewProfile {
                full_name: Some(MEMBER_NAME.to_string()),
                ..NewProfile::for_user(actor, 1)
            })
            .execute(&mut *conn)
            .await
            .expect("member profile");

        OrderDetailFixture {
            order_id: order.id,
            member_id: member.id,
            unit_id: unit.id,
            category_id: category.id,
            product_id: product.id,
            actor_id: actor,
        }
    }

    pub async fn cleanup(db: &TestDb, fixture: &OrderDetailFixture) {
        let mut conn = db.pool().get().await.expect("db connection");
        diesel::delete(
            backend::db::schema::order_items::table
                .filter(backend::db::schema::order_items::order_id.eq(fixture.order_id)),
        )
        .execute(&mut *conn)
        .await
        .expect("delete order items");
        diesel::delete(backend::db::schema::orders::table.find(fixture.order_id))
            .execute(&mut *conn)
            .await
            .expect("delete order");
        diesel::delete(backend::db::schema::members::table.find(fixture.member_id))
            .execute(&mut *conn)
            .await
            .expect("delete member");
        diesel::delete(backend::db::schema::products::table.find(fixture.product_id))
            .execute(&mut *conn)
            .await
            .expect("delete product");
        diesel::delete(backend::db::schema::categories::table.find(fixture.category_id))
            .execute(&mut *conn)
            .await
            .expect("delete category");
        diesel::delete(backend::db::schema::units::table.find(fixture.unit_id))
            .execute(&mut *conn)
            .await
            .expect("delete unit");
        diesel::delete(
            backend::db::schema::profiles::table
                .filter(backend::db::schema::profiles::user_id.eq(fixture.actor_id)),
        )
        .execute(&mut *conn)
        .await
        .expect("delete member profile");
    }
}

#[actix_web::test]
async fn order_detail_aggregates_member_unit_profile_and_items() {
    seed_catalog();
    let db = TestDb::new().await;
    let support = subject_with_roles(&db, &["support"]).await;
    let fixture = order_detail_fixture::seed(&db, support).await;
    let app = catalog_admin_app!(&db);
    let config = test_config();

    let req = test::TestRequest::get()
        .uri(&format!("/admin/orders/{}/detail", fixture.order_id))
        .insert_header((
            actix_web::http::header::AUTHORIZATION,
            format!("Bearer {}", bearer(&config, support)),
        ))
        .to_request();
    let resp = test::call_service(&app, req).await;
    let status = resp.status();
    let bytes = actix_web::body::to_bytes(resp.into_body())
        .await
        .expect("body bytes");
    order_detail_fixture::cleanup(&db, &fixture).await;
    assert_eq!(
        status,
        StatusCode::OK,
        "the support role reads the aggregate by its parent order authority"
    );

    let json: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(json["order"]["id"], fixture.order_id.to_string());
    assert_eq!(json["order"]["status"], "Open");
    assert_eq!(json["order"]["payment_method"], "MutualCredit");
    assert_eq!(
        json["order"]["total_amount_cents"],
        i64::from(order_detail_fixture::QUANTITY) * order_detail_fixture::UNIT_PRICE_CENTS
    );
    assert!(json["order"]["pickup_code"].is_string());
    assert!(json["order"]["created_at"].is_string());
    assert_eq!(json["member"]["id"], fixture.member_id.to_string());
    assert_eq!(json["member"]["status"], "Active");
    assert!(json["member"]["membership_number"].is_string());
    assert_eq!(json["unit"]["id"], fixture.unit_id.to_string());
    assert_eq!(json["unit"]["state"], "CE");
    assert!(json["unit"]["name"].is_string());
    assert_eq!(json["member_name"], order_detail_fixture::MEMBER_NAME);

    let items = json["items"].as_array().expect("items array");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["product_name"], order_detail_fixture::PRODUCT_NAME);
    assert_eq!(items[0]["quantity"], order_detail_fixture::QUANTITY);
    assert_eq!(
        items[0]["unit_price_cents"],
        order_detail_fixture::UNIT_PRICE_CENTS
    );
    assert_eq!(
        items[0]["line_total_cents"],
        i64::from(order_detail_fixture::QUANTITY) * order_detail_fixture::UNIT_PRICE_CENTS
    );
}

#[actix_web::test]
async fn order_detail_requires_order_read_and_reports_missing() {
    seed_catalog();
    let db = TestDb::new().await;
    let viewer = subject_with_roles(&db, &["viewer"]).await;
    let app = catalog_admin_app!(&db);
    let config = test_config();

    let req = test::TestRequest::get()
        .uri(&format!("/admin/orders/{}/detail", Uuid::new_v4()))
        .insert_header((
            actix_web::http::header::AUTHORIZATION,
            format!("Bearer {}", bearer(&config, viewer)),
        ))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    let support = subject_with_roles(&db, &["support"]).await;
    let req = test::TestRequest::get()
        .uri(&format!("/admin/orders/{}/detail", Uuid::new_v4()))
        .insert_header((
            actix_web::http::header::AUTHORIZATION,
            format!("Bearer {}", bearer(&config, support)),
        ))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

// ---------------------------------------------------------------------------
// Purchase request aggregate detail.
// ---------------------------------------------------------------------------

mod purchase_request_detail_fixture {
    use super::*;
    use backend::models::product::{NewProduct, Product, ProductStatus, UnitOfMeasure};
    use backend::models::profile::NewProfile;
    use backend::models::purchase_request::{
        NewPurchaseRequest, PurchaseRequest, PurchaseRequestStatus,
    };
    use backend::models::purchase_request_item::NewPurchaseRequestItem;

    pub const REQUESTER_NAME: &str = "Request Owner";
    pub const PRODUCT_NAME: &str = "Feijao 1kg";
    pub const REQUESTED_QTY: i32 = 12;

    pub struct PurchaseRequestDetailFixture {
        pub request_id: Uuid,
        pub unit_id: Uuid,
        pub category_id: Uuid,
        pub product_id: Uuid,
        pub actor_id: Uuid,
    }

    pub async fn seed(db: &TestDb, actor: Uuid) -> PurchaseRequestDetailFixture {
        let mut conn = db.pool().get().await.expect("db connection");

        let unit = diesel::insert_into(backend::db::schema::units::table)
            .values(&NewUnit {
                name: format!("HTTP PR Unit {}", Uuid::new_v4()),
                city: "Recife".to_string(),
                state: "PE".to_string(),
                status: UnitStatus::Active,
            })
            .returning(Unit::as_returning())
            .get_result(&mut *conn)
            .await
            .expect("unit");

        let category = diesel::insert_into(backend::db::schema::categories::table)
            .values(&NewCategory {
                slug: format!("http-pr-cat-{}", Uuid::new_v4()),
                name: "HTTP PR Category".to_string(),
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
                name: PRODUCT_NAME.to_string(),
                description: None,
                unit_of_measure: UnitOfMeasure::Kg,
                market_price_cents: 1000,
                cost_price_cents: None,
                discount_percent: 0,
                barcode: None,
                brand: None,
                expires_on: None,
                stock_quantity: 0,
                min_stock_quantity: 0,
                status: ProductStatus::Active,
            })
            .returning(Product::as_returning())
            .get_result(&mut *conn)
            .await
            .expect("product");

        let purchase_request = diesel::insert_into(backend::db::schema::purchase_requests::table)
            .values(&NewPurchaseRequest {
                created_by: actor,
                status: PurchaseRequestStatus::Quoting,
            })
            .returning(PurchaseRequest::as_returning())
            .get_result(&mut *conn)
            .await
            .expect("purchase request");

        diesel::insert_into(backend::db::schema::purchase_request_items::table)
            .values(&NewPurchaseRequestItem {
                purchase_request_id: purchase_request.id,
                product_id: product.id,
                quantity: REQUESTED_QTY,
            })
            .execute(&mut *conn)
            .await
            .expect("purchase request item");

        diesel::insert_into(backend::db::schema::profiles::table)
            .values(NewProfile {
                full_name: Some(REQUESTER_NAME.to_string()),
                ..NewProfile::for_user(actor, 1)
            })
            .execute(&mut *conn)
            .await
            .expect("profile");

        PurchaseRequestDetailFixture {
            request_id: purchase_request.id,
            unit_id: unit.id,
            category_id: category.id,
            product_id: product.id,
            actor_id: actor,
        }
    }

    pub async fn cleanup(db: &TestDb, fixture: &PurchaseRequestDetailFixture) {
        let mut conn = db.pool().get().await.expect("db connection");
        diesel::delete(backend::db::schema::purchase_request_items::table.filter(
            backend::db::schema::purchase_request_items::purchase_request_id.eq(fixture.request_id),
        ))
        .execute(&mut *conn)
        .await
        .expect("delete request items");
        diesel::delete(backend::db::schema::purchase_requests::table.find(fixture.request_id))
            .execute(&mut *conn)
            .await
            .expect("delete request");
        diesel::delete(backend::db::schema::products::table.find(fixture.product_id))
            .execute(&mut *conn)
            .await
            .expect("delete product");
        diesel::delete(backend::db::schema::categories::table.find(fixture.category_id))
            .execute(&mut *conn)
            .await
            .expect("delete category");
        diesel::delete(backend::db::schema::units::table.find(fixture.unit_id))
            .execute(&mut *conn)
            .await
            .expect("delete unit");
        diesel::delete(
            backend::db::schema::profiles::table
                .filter(backend::db::schema::profiles::user_id.eq(fixture.actor_id)),
        )
        .execute(&mut *conn)
        .await
        .expect("delete profile");
    }
}

#[actix_web::test]
async fn purchase_request_detail_aggregates_requester_and_items() {
    seed_catalog();
    let db = TestDb::new().await;
    let manager = subject_with_roles(&db, &["manager"]).await;
    let fixture = purchase_request_detail_fixture::seed(&db, manager).await;
    let app = catalog_admin_app!(&db);
    let config = test_config();

    let req = test::TestRequest::get()
        .uri(&format!(
            "/admin/purchase-requests/{}/detail",
            fixture.request_id
        ))
        .insert_header((
            actix_web::http::header::AUTHORIZATION,
            format!("Bearer {}", bearer(&config, manager)),
        ))
        .to_request();
    let resp = test::call_service(&app, req).await;
    let status = resp.status();
    let bytes = actix_web::body::to_bytes(resp.into_body())
        .await
        .expect("body bytes");
    purchase_request_detail_fixture::cleanup(&db, &fixture).await;
    assert_eq!(
        status,
        StatusCode::OK,
        "manager reads purchase request detail by parent authority"
    );

    let json: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(json["request"]["id"], fixture.request_id.to_string());
    assert_eq!(json["request"]["status"], "Quoting");
    assert_eq!(
        json["requester_name"],
        purchase_request_detail_fixture::REQUESTER_NAME
    );
    let items = json["items"].as_array().expect("items array");
    assert_eq!(items.len(), 1);
    assert_eq!(
        items[0]["product_name"],
        purchase_request_detail_fixture::PRODUCT_NAME
    );
    assert_eq!(
        items[0]["requested_quantity"],
        purchase_request_detail_fixture::REQUESTED_QTY
    );
    assert_eq!(items[0]["unit_of_measure"], "Kg");
}

#[actix_web::test]
async fn purchase_request_detail_requires_read_and_reports_missing() {
    seed_catalog();
    let db = TestDb::new().await;
    let viewer = subject_with_roles(&db, &["viewer"]).await;
    let app = catalog_admin_app!(&db);
    let config = test_config();

    let req = test::TestRequest::get()
        .uri(&format!(
            "/admin/purchase-requests/{}/detail",
            Uuid::new_v4()
        ))
        .insert_header((
            actix_web::http::header::AUTHORIZATION,
            format!("Bearer {}", bearer(&config, viewer)),
        ))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    let manager = subject_with_roles(&db, &["manager"]).await;
    let req = test::TestRequest::get()
        .uri(&format!(
            "/admin/purchase-requests/{}/detail",
            Uuid::new_v4()
        ))
        .insert_header((
            actix_web::http::header::AUTHORIZATION,
            format!("Bearer {}", bearer(&config, manager)),
        ))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}
