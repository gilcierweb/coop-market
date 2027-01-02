//! HTTP integration tests for the member portal order endpoints.
//!
//! Exercises the real JWT extractor and the AppContainer-wired OrderService
//! through the `/portal` scope, the same way the Nuxt portal calls the API.

use std::sync::Arc;

use actix_web::http::StatusCode;
use actix_web::{App, test, web};
use deadpool::managed::Pool;
use deadpool_redis::{Config as RedisConfig, Runtime};
use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use diesel_async::pooled_connection::AsyncDieselConnectionManager;
use serde_json::{Value, json};
use uuid::Uuid;

use backend::config::test_config::test_config;
use backend::controllers::portal_orders_controller;
use backend::middleware::auth::{JwtAuth, JwtAuthConfig, create_token};
use backend::middleware::csrf_protection::CsrfProtection;
use backend::models::category::NewCategory;
use backend::models::credit_ledger::NewCreditLedger;
use backend::models::member::{MemberStatus, NewMember};
use backend::models::product::{NewProduct, ProductStatus, UnitOfMeasure};
use backend::models::unit::{NewUnit, UnitStatus};
use backend::repositories::AppContainer;
use backend::security::SecurityService;

type DbPool = Pool<AsyncDieselConnectionManager<diesel_async::AsyncPgConnection>>;

fn database_url() -> String {
    std::env::var("DATABASE_URL_TEST")
        .unwrap_or_else(|_| "postgres://postgres:gil123@localhost:5432/test_db".to_string())
}

fn redis_pool() -> deadpool_redis::Pool {
    let url =
        std::env::var("REDIS_URL_TEST").unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string());
    let mut config = RedisConfig::from_url(&url);
    config.pool = Some(deadpool_redis::PoolConfig::new(5));
    config
        .create_pool(Some(Runtime::Tokio1))
        .expect("redis pool")
}

fn token_for(user_id: Uuid) -> String {
    let config = test_config();
    create_token(
        user_id,
        Uuid::new_v4(),
        1,
        &config.jwt_secret,
        3600,
        &config.jwt_audience,
    )
    .expect("token")
}

struct PortalFixture {
    pool: DbPool,
    user_id: Uuid,
    unit_id: Uuid,
    category_id: Uuid,
    member_id: Uuid,
    product_id: Uuid,
    product_name: String,
    extra_member_id: Option<Uuid>,
    extra_user_id: Option<Uuid>,
}

impl PortalFixture {
    async fn new() -> Self {
        let manager =
            AsyncDieselConnectionManager::<diesel_async::AsyncPgConnection>::new(database_url());
        let pool: DbPool = Pool::builder(manager).max_size(4).build().expect("pool");
        let mut conn = pool.get().await.expect("conn");

        let config = test_config();
        let security = SecurityService::from_config(&config).expect("security");
        let email = format!("portal-order-{}@example.com", Uuid::new_v4());
        let protected = security.protect_email(&email).expect("protect");

        let user_id = diesel::insert_into(backend::db::schema::users::table)
            .values((
                backend::db::schema::users::email_blind_index.eq(&protected.blind_index),
                backend::db::schema::users::email_encrypted.eq(&protected.encrypted),
                backend::db::schema::users::encryption_key_version.eq(protected.key_version),
                backend::db::schema::users::encrypted_password.eq("hash"),
                backend::db::schema::users::confirmed_at.eq(Some(time::OffsetDateTime::now_utc())),
            ))
            .returning(backend::db::schema::users::id)
            .get_result(&mut *conn)
            .await
            .expect("user");

        let unit = diesel::insert_into(backend::db::schema::units::table)
            .values(&NewUnit {
                name: format!("Portal Unit {}", Uuid::new_v4()),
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
                slug: format!("portal-cat-{}", Uuid::new_v4()),
                name: "Portal Category".to_string(),
            })
            .returning(backend::models::category::Category::as_returning())
            .get_result(&mut *conn)
            .await
            .expect("category");

        let member = diesel::insert_into(backend::db::schema::members::table)
            .values(&NewMember {
                user_id,
                unit_id: unit.id,
                membership_number: format!("P-{}", Uuid::new_v4()),
                status: MemberStatus::Active,
                joined_at: Some(
                    time::Date::from_calendar_date(2026, time::Month::December, 31).expect("date"),
                ),
            })
            .returning(backend::models::member::Member::as_returning())
            .get_result(&mut *conn)
            .await
            .expect("member");

        diesel::insert_into(backend::db::schema::credit_ledgers::table)
            .values(&NewCreditLedger {
                member_id: member.id,
                credit_limit_cents: 100_000,
            })
            .execute(&mut *conn)
            .await
            .expect("ledger");

        let product_name = format!("Portal Produto {}", Uuid::new_v4());
        let product = diesel::insert_into(backend::db::schema::products::table)
            .values(&NewProduct {
                unit_id: unit.id,
                category_id: category.id,
                supplier_id: None,
                name: product_name.clone(),
                description: None,
                unit_of_measure: UnitOfMeasure::Unit,
                market_price_cents: 1000,
                cost_price_cents: None,
                discount_percent: 20,
                barcode: None,
                brand: None,
                expires_on: None,
                stock_quantity: 10,
                min_stock_quantity: 1,
                status: ProductStatus::Active,
            })
            .returning(backend::models::product::Product::as_returning())
            .get_result(&mut *conn)
            .await
            .expect("product");

        Self {
            pool,
            user_id,
            unit_id: unit.id,
            category_id: category.id,
            member_id: member.id,
            product_id: product.id,
            product_name,
            extra_member_id: None,
            extra_user_id: None,
        }
    }

    /// A second member in the same unit, used for the ownership check.
    async fn add_other_member(&mut self) -> Uuid {
        let mut conn = self.pool.get().await.expect("conn");
        let config = test_config();
        let security = SecurityService::from_config(&config).expect("security");
        let email = format!("portal-other-{}@example.com", Uuid::new_v4());
        let protected = security.protect_email(&email).expect("protect");

        let other_user = diesel::insert_into(backend::db::schema::users::table)
            .values((
                backend::db::schema::users::email_blind_index.eq(&protected.blind_index),
                backend::db::schema::users::email_encrypted.eq(&protected.encrypted),
                backend::db::schema::users::encryption_key_version.eq(protected.key_version),
                backend::db::schema::users::encrypted_password.eq("hash"),
                backend::db::schema::users::confirmed_at.eq(Some(time::OffsetDateTime::now_utc())),
            ))
            .returning(backend::db::schema::users::id)
            .get_result(&mut *conn)
            .await
            .expect("other user");

        let other_member = diesel::insert_into(backend::db::schema::members::table)
            .values(&NewMember {
                user_id: other_user,
                unit_id: self.unit_id,
                membership_number: format!("P2-{}", Uuid::new_v4()),
                status: MemberStatus::Active,
                joined_at: None,
            })
            .returning(backend::models::member::Member::as_returning())
            .get_result(&mut *conn)
            .await
            .expect("other member");

        self.extra_user_id = Some(other_user);
        self.extra_member_id = Some(other_member.id);
        other_user
    }

    async fn cleanup(self) {
        let mut conn = self.pool.get().await.expect("conn");
        use backend::db::schema::{
            categories, credit_ledgers, financial_entries, members, orders, products,
            stock_movements, units, users,
        };
        let member_ids = vec![Some(self.member_id), self.extra_member_id]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>();
        let user_ids = vec![Some(self.user_id), self.extra_user_id]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>();

        let order_ids: Vec<Uuid> = orders::table
            .filter(orders::member_id.eq_any(member_ids.clone()))
            .select(orders::id)
            .load(&mut *conn)
            .await
            .unwrap_or_default();

        let _ = diesel::delete(
            stock_movements::table.filter(stock_movements::order_id.eq_any(order_ids.clone())),
        )
        .execute(&mut *conn)
        .await;
        let _ = diesel::delete(
            financial_entries::table.filter(financial_entries::order_id.eq_any(order_ids.clone())),
        )
        .execute(&mut *conn)
        .await;
        let _ = diesel::delete(
            backend::db::schema::payments::table
                .filter(backend::db::schema::payments::member_id.eq_any(member_ids.clone())),
        )
        .execute(&mut *conn)
        .await;
        let _ = diesel::delete(orders::table.filter(orders::id.eq_any(order_ids)))
            .execute(&mut *conn)
            .await;
        let _ = diesel::delete(
            credit_ledgers::table.filter(credit_ledgers::member_id.eq_any(member_ids.clone())),
        )
        .execute(&mut *conn)
        .await;
        let _ = diesel::delete(
            stock_movements::table.filter(stock_movements::product_id.eq(self.product_id)),
        )
        .execute(&mut *conn)
        .await;
        let _ = diesel::delete(members::table.filter(members::id.eq_any(member_ids)))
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
        let _ = diesel::delete(users::table.filter(users::id.eq_any(user_ids)))
            .execute(&mut *conn)
            .await;
    }
}

macro_rules! portal_app {
    ($fixture:expr) => {{
        let config = Arc::new(test_config());
        let redis = redis_pool();
        let container = web::Data::new(AppContainer::new(
            $fixture.pool.clone(),
            redis,
            (*config).clone(),
        ));
        test::init_service(
            App::new().app_data(container).service(
                web::scope("/portal")
                    .wrap(CsrfProtection::new(vec![]))
                    .wrap(JwtAuth::new(JwtAuthConfig::new(vec![])))
                    .configure(portal_orders_controller::config),
            ),
        )
        .await
    }};
}

async fn json_body(response: actix_web::dev::ServiceResponse) -> (StatusCode, Value) {
    let status = response.status();
    let bytes = actix_web::body::to_bytes(response.into_body())
        .await
        .expect("body");
    (status, serde_json::from_slice(&bytes).expect("json"))
}

#[actix_web::test]
async fn portal_order_lifecycle_over_http() {
    let fixture = PortalFixture::new().await;
    let app = portal_app!(&fixture);
    let token = token_for(fixture.user_id);

    let create = test::TestRequest::post()
        .uri("/portal/orders")
        .insert_header(("authorization", format!("Bearer {token}")))
        .set_json(json!({
            "payment_method": "upfront",
            "items": [{ "product_id": fixture.product_id, "quantity": 2 }]
        }))
        .to_request();
    let (status, body) = json_body(test::call_service(&app, create).await).await;
    assert_eq!(status, StatusCode::CREATED, "create body: {body}");
    let order_id = body["order"]["id"].as_str().expect("order id").to_string();
    assert_eq!(body["order"]["total_amount_cents"], 1600);
    assert_eq!(body["order"]["unit_id"], fixture.unit_id.to_string());
    assert_eq!(body["items"].as_array().map(|items| items.len()), Some(1));

    let list = test::TestRequest::get()
        .uri("/portal/orders")
        .insert_header(("authorization", format!("Bearer {token}")))
        .to_request();
    let (status, body) = json_body(test::call_service(&app, list).await).await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        body.as_array()
            .expect("array")
            .iter()
            .any(|order| order["id"] == order_id)
    );

    let detail = test::TestRequest::get()
        .uri(&format!("/portal/orders/{order_id}"))
        .insert_header(("authorization", format!("Bearer {token}")))
        .to_request();
    let (status, body) = json_body(test::call_service(&app, detail).await).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["order"]["id"], order_id);
    let detail_items = body["items"].as_array().expect("detail items");
    assert_eq!(detail_items.len(), 1);
    // The portal detail carries the product name so the member never sees a
    // bare product UUID, plus the line total for the receipt view.
    assert_eq!(detail_items[0]["product_name"], fixture.product_name);
    assert_eq!(detail_items[0]["line_total_cents"], 1600);

    let cancel = test::TestRequest::post()
        .uri(&format!("/portal/orders/{order_id}/cancel"))
        .insert_header(("authorization", format!("Bearer {token}")))
        .to_request();
    let (status, body) = json_body(test::call_service(&app, cancel).await).await;
    assert_eq!(status, StatusCode::OK, "cancel body: {body}");
    // The smallint enum serializes as its Rust variant name (the wire label
    // mapping lives in the frontend status dictionary).
    assert_eq!(body["status"], "Cancelled");

    fixture.cleanup().await;
}

#[actix_web::test]
async fn portal_orders_require_authentication() {
    let fixture = PortalFixture::new().await;
    let app = portal_app!(&fixture);

    // The JWT middleware rejects before a handler runs, so the service returns
    // an `Err` carrying the real 401 response rather than an `Ok` response.
    let result = test::try_call_service(
        &app,
        test::TestRequest::get().uri("/portal/orders").to_request(),
    )
    .await;
    let status = match result {
        Ok(response) => response.status(),
        Err(error) => error.as_response_error().status_code(),
    };
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    fixture.cleanup().await;
}

#[actix_web::test]
async fn a_member_cannot_read_another_members_order() {
    let mut fixture = PortalFixture::new().await;
    let owner_token = token_for(fixture.user_id);
    let other_user = fixture.add_other_member().await;
    let other_token = token_for(other_user);
    let app = portal_app!(&fixture);

    let create = test::TestRequest::post()
        .uri("/portal/orders")
        .insert_header(("authorization", format!("Bearer {owner_token}")))
        .set_json(json!({
            "payment_method": "upfront",
            "items": [{ "product_id": fixture.product_id, "quantity": 1 }]
        }))
        .to_request();
    let (_, body) = json_body(test::call_service(&app, create).await).await;
    let order_id = body["order"]["id"].as_str().expect("order id").to_string();

    let response = test::call_service(
        &app,
        test::TestRequest::get()
            .uri(&format!("/portal/orders/{order_id}"))
            .insert_header(("authorization", format!("Bearer {other_token}")))
            .to_request(),
    )
    .await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    fixture.cleanup().await;
}

#[actix_web::test]
async fn pix_order_over_http_returns_br_code_and_detail_pix_block() {
    let fixture = PortalFixture::new().await;
    let app = portal_app!(&fixture);
    let token = token_for(fixture.user_id);

    let create = test::TestRequest::post()
        .uri("/portal/orders")
        .insert_header(("authorization", format!("Bearer {token}")))
        .set_json(json!({
            "payment_method": "pix",
            "items": [{ "product_id": fixture.product_id, "quantity": 1 }]
        }))
        .to_request();
    let (status, body) = json_body(test::call_service(&app, create).await).await;
    assert_eq!(status, StatusCode::CREATED, "create body: {body}");

    let order_id = body["order"]["id"].as_str().expect("order id").to_string();
    let pickup_code = body["order"]["pickup_code"]
        .as_str()
        .expect("pickup code on order");
    assert_eq!(pickup_code.len(), 8);

    let br_code = body["pix"]["br_code"].as_str().expect("pix br code");
    assert!(br_code.starts_with("000201"));
    assert_eq!(body["pix"]["txid"], pickup_code);

    let detail = test::TestRequest::get()
        .uri(&format!("/portal/orders/{order_id}"))
        .insert_header(("authorization", format!("Bearer {token}")))
        .to_request();
    let (status, detail_body) = json_body(test::call_service(&app, detail).await).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(detail_body["order"]["pickup_code"], pickup_code);
    assert_eq!(detail_body["pix"]["status"], "Pending");
    assert!(
        detail_body["pix"]["br_code"]
            .as_str()
            .is_some_and(|code| code.starts_with("000201")),
        "pending Pix order detail carries the payable BR Code"
    );

    fixture.cleanup().await;
}
