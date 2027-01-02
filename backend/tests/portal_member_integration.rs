//! HTTP integration tests for the member portal statement and member card.
//!
//! The statement balance is derived from the append-only financial entries,
//! never from the editable ledger projection, and both endpoints stay inside
//! the caller's own member record.

use actix_web::http::StatusCode;
use actix_web::{App, test, web};
use deadpool::managed::Pool;
use deadpool_redis::{Config as RedisConfig, Runtime};
use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use diesel_async::pooled_connection::AsyncDieselConnectionManager;
use serde_json::Value;
use uuid::Uuid;

use backend::config::test_config::test_config;
use backend::controllers::portal_member_controller;
use backend::middleware::auth::{JwtAuth, JwtAuthConfig, create_token};
use backend::middleware::csrf_protection::CsrfProtection;
use backend::models::financial_entry::{FinancialEntryType, NewFinancialEntry};
use backend::models::member::{MemberStatus, NewMember};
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
    member_id: Uuid,
    membership_number: String,
    unit_name: String,
    outsider_user_id: Uuid,
}

impl PortalFixture {
    async fn new() -> Self {
        let manager =
            AsyncDieselConnectionManager::<diesel_async::AsyncPgConnection>::new(database_url());
        let pool: DbPool = Pool::builder(manager).max_size(4).build().expect("pool");
        let mut conn = pool.get().await.expect("conn");

        let security = SecurityService::from_config(&test_config()).expect("security");
        let user_id = insert_user(&mut conn, &security, "portal-member").await;
        let outsider_user_id = insert_user(&mut conn, &security, "portal-outsider").await;

        let unit_name = format!("Portal Member Unit {}", Uuid::new_v4());
        let unit = diesel::insert_into(backend::db::schema::units::table)
            .values(&NewUnit {
                name: unit_name.clone(),
                city: "Fortaleza".to_string(),
                state: "CE".to_string(),
                status: UnitStatus::Active,
            })
            .returning(backend::models::unit::Unit::as_returning())
            .get_result(&mut *conn)
            .await
            .expect("unit");

        let membership_number = format!("M-{}", Uuid::new_v4());
        let member = diesel::insert_into(backend::db::schema::members::table)
            .values(&NewMember {
                user_id,
                unit_id: unit.id,
                membership_number: membership_number.clone(),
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
            .values(&backend::models::credit_ledger::NewCreditLedger {
                member_id: member.id,
                credit_limit_cents: 100_000,
            })
            .execute(&mut *conn)
            .await
            .expect("ledger");

        // A purchase debit of 5000 and a payment credit of 2000: the derived
        // balance must be -3000 regardless of what the ledger projection says.
        for (entry_type, amount) in [
            (FinancialEntryType::PurchaseDebit, 5_000),
            (FinancialEntryType::PaymentCredit, 2_000),
        ] {
            diesel::insert_into(backend::db::schema::financial_entries::table)
                .values(&NewFinancialEntry {
                    member_id: member.id,
                    order_id: None,
                    payment_id: None,
                    surplus_id: None,
                    reverses_entry_id: None,
                    entry_type,
                    amount_cents: amount,
                    reference_note: None,
                    created_by: user_id,
                })
                .execute(&mut *conn)
                .await
                .expect("entry");
        }

        // The projection deliberately disagrees with the entries: the portal
        // must report the derived balance, not this stale number.
        diesel::update(backend::db::schema::credit_ledgers::table)
            .filter(backend::db::schema::credit_ledgers::member_id.eq(member.id))
            .set(backend::db::schema::credit_ledgers::balance_cents.eq(999_999))
            .execute(&mut *conn)
            .await
            .expect("stale ledger");

        Self {
            pool,
            user_id,
            member_id: member.id,
            membership_number,
            unit_name,
            outsider_user_id,
        }
    }

    async fn cleanup(self) {
        let mut conn = self.pool.get().await.expect("conn");
        use backend::db::schema::{credit_ledgers, financial_entries, members, units, users};
        let member = members::table
            .find(self.member_id)
            .first::<backend::models::member::Member>(&mut *conn)
            .await
            .expect("member row");
        let _ = diesel::delete(
            financial_entries::table.filter(financial_entries::member_id.eq(self.member_id)),
        )
        .execute(&mut *conn)
        .await;
        let _ = diesel::delete(
            credit_ledgers::table.filter(credit_ledgers::member_id.eq(self.member_id)),
        )
        .execute(&mut *conn)
        .await;
        let _ = diesel::delete(members::table.find(self.member_id))
            .execute(&mut *conn)
            .await;
        let _ = diesel::delete(units::table.find(member.unit_id))
            .execute(&mut *conn)
            .await;
        let _ = diesel::delete(
            users::table.filter(users::id.eq_any(vec![self.user_id, self.outsider_user_id])),
        )
        .execute(&mut *conn)
        .await;
    }
}

async fn insert_user(
    conn: &mut diesel_async::AsyncPgConnection,
    security: &SecurityService,
    prefix: &str,
) -> Uuid {
    let email = format!("{prefix}-{}@example.com", Uuid::new_v4());
    let protected = security.protect_email(&email).expect("protect");
    diesel::insert_into(backend::db::schema::users::table)
        .values((
            backend::db::schema::users::email_blind_index.eq(&protected.blind_index),
            backend::db::schema::users::email_encrypted.eq(&protected.encrypted),
            backend::db::schema::users::encryption_key_version.eq(protected.key_version),
            backend::db::schema::users::encrypted_password.eq("hash"),
            backend::db::schema::users::confirmed_at.eq(Some(time::OffsetDateTime::now_utc())),
        ))
        .returning(backend::db::schema::users::id)
        .get_result(conn)
        .await
        .expect("user")
}

macro_rules! portal_app {
    ($pool:expr) => {{
        let container = web::Data::new(AppContainer::new($pool, redis_pool(), test_config()));
        test::init_service(
            App::new().app_data(container).service(
                web::scope("/portal")
                    .wrap(CsrfProtection::new(vec![]))
                    .wrap(JwtAuth::new(JwtAuthConfig::new(vec![])))
                    .configure(portal_member_controller::config),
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
async fn statement_derives_the_balance_from_the_entries() {
    let fixture = PortalFixture::new().await;
    let app = portal_app!(fixture.pool.clone());
    let token = token_for(fixture.user_id);

    let request = test::TestRequest::get()
        .uri("/portal/statement")
        .insert_header(("authorization", format!("Bearer {token}")))
        .to_request();
    let (status, body) = json_body(test::call_service(&app, request).await).await;
    assert_eq!(status, StatusCode::OK, "statement body: {body}");

    assert_eq!(body["credit_limit_cents"], 100_000);
    // Derived from -5000 + 2000, never the stale 999999 projection.
    assert_eq!(body["balance_cents"], -3_000);
    let entries = body["entries"].as_array().expect("entries");
    assert_eq!(entries.len(), 2);

    fixture.cleanup().await;
}

#[actix_web::test]
async fn member_card_exposes_the_membership_of_the_owner() {
    let fixture = PortalFixture::new().await;
    let app = portal_app!(fixture.pool.clone());
    let token = token_for(fixture.user_id);

    let request = test::TestRequest::get()
        .uri("/portal/member-card")
        .insert_header(("authorization", format!("Bearer {token}")))
        .to_request();
    let (status, body) = json_body(test::call_service(&app, request).await).await;
    assert_eq!(status, StatusCode::OK, "member card body: {body}");

    assert_eq!(body["membership_number"], fixture.membership_number);
    assert_eq!(body["status"], "Active");
    assert_eq!(body["unit"]["name"], fixture.unit_name);
    assert_eq!(body["unit"]["city"], "Fortaleza");

    fixture.cleanup().await;
}

#[actix_web::test]
async fn surplus_estimate_reports_the_current_month_volume_of_the_member_and_unit() {
    use backend::db::schema::{financial_entries, members, users};

    let fixture = PortalFixture::new().await;
    let app = portal_app!(fixture.pool.clone());
    let token = token_for(fixture.user_id);

    // A second active member of the same unit moves 3000, so the unit total
    // proves larger than the caller's own volume. Both debits carry the
    // column default (now), inside the current month.
    let mut conn = fixture.pool.get().await.expect("conn");
    let security = SecurityService::from_config(&test_config()).expect("security");
    let second_user = insert_user(&mut conn, &security, "portal-second").await;
    let unit_id: Uuid = members::table
        .filter(members::id.eq(fixture.member_id))
        .select(members::unit_id)
        .first(&mut conn)
        .await
        .expect("unit lookup");
    let second_member_id: Uuid = diesel::insert_into(members::table)
        .values(&NewMember {
            user_id: second_user,
            unit_id,
            membership_number: format!("M-{}", Uuid::new_v4()),
            status: MemberStatus::Active,
            joined_at: None,
        })
        .returning(members::id)
        .get_result(&mut conn)
        .await
        .expect("second member");
    diesel::insert_into(financial_entries::table)
        .values(&NewFinancialEntry {
            member_id: second_member_id,
            order_id: None,
            payment_id: None,
            surplus_id: None,
            reverses_entry_id: None,
            entry_type: FinancialEntryType::PurchaseDebit,
            amount_cents: 3_000,
            reference_note: None,
            created_by: second_user,
        })
        .execute(&mut conn)
        .await
        .expect("second debit");

    let request = test::TestRequest::get()
        .uri("/portal/surpluses/estimate")
        .insert_header(("authorization", format!("Bearer {token}")))
        .to_request();
    let (status, body) = json_body(test::call_service(&app, request).await).await;
    assert_eq!(status, StatusCode::OK, "estimate body: {body}");

    // The fixture debit (5000) is the caller's volume; the unit total adds
    // the second member's (3000).
    assert_eq!(body["member_volume_cents"], 5_000);
    assert_eq!(body["unit_total_volume_cents"], 8_000);

    // The period spans the whole current calendar month at UTC midnight.
    let period_start = body["period_start"].as_str().expect("period_start");
    let period_end = body["period_end"].as_str().expect("period_end");
    assert!(period_start.contains("T00:00:00"), "start: {period_start}");
    assert!(period_end.contains("T00:00:00"), "end: {period_end}");
    assert!(period_start < period_end, "start: {period_start}");

    let _ = diesel::delete(
        financial_entries::table.filter(financial_entries::member_id.eq(second_member_id)),
    )
    .execute(&mut conn)
    .await;
    let _ = diesel::delete(members::table.find(second_member_id))
        .execute(&mut conn)
        .await;
    let _ = diesel::delete(users::table.find(second_user))
        .execute(&mut conn)
        .await;

    fixture.cleanup().await;
}

#[actix_web::test]
async fn a_user_without_a_member_record_is_refused() {
    let fixture = PortalFixture::new().await;
    let app = portal_app!(fixture.pool.clone());
    let token = token_for(fixture.outsider_user_id);

    let statement = test::TestRequest::get()
        .uri("/portal/statement")
        .insert_header(("authorization", format!("Bearer {token}")))
        .to_request();
    let (status, _) = json_body(test::call_service(&app, statement).await).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let card = test::TestRequest::get()
        .uri("/portal/member-card")
        .insert_header(("authorization", format!("Bearer {token}")))
        .to_request();
    let (status, _) = json_body(test::call_service(&app, card).await).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    fixture.cleanup().await;
}

#[actix_web::test]
async fn the_scope_stays_closed_without_a_token() {
    let fixture = PortalFixture::new().await;
    let app = portal_app!(fixture.pool.clone());

    let result = test::try_call_service(
        &app,
        test::TestRequest::get()
            .uri("/portal/statement")
            .to_request(),
    )
    .await;
    let status = match result {
        Ok(response) => response.status(),
        Err(error) => error.as_response_error().status_code(),
    };
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    fixture.cleanup().await;
}
