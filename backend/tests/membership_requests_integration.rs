//! Integration tests for the membership request flow (plan slice 1.2).
//!
//! A candidate submits an application from the portal; the administration
//! decides it (approve/reject) under the Members authority. The rules under
//! test: one pending application per user at a time, existing members do not
//! apply, and a decision is only possible from the pending state.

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
use backend::controllers::membership_requests_controller;
use backend::controllers::portal_membership_controller;
use backend::db::schema::{roles, units, users, users_roles};
use backend::middleware::auth::{JwtAuth, JwtAuthConfig, create_token};
use backend::middleware::csrf_protection::CsrfProtection;
use backend::models::unit::{NewUnit, UnitStatus};
use backend::repositories::AppContainer;
use backend::security::SecurityService;
use backend::services::rbac_catalog_service;

type DbPool = Pool<AsyncDieselConnectionManager<diesel_async::AsyncPgConnection>>;

static CATALOG_SEED_MUTEX: std::sync::Mutex<()> = std::sync::Mutex::new(());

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

fn seed_catalog() {
    let _guard = CATALOG_SEED_MUTEX
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let mut conn =
        diesel::PgConnection::establish(&database_url()).expect("connect for the catalog seed");
    rbac_catalog_service::ensure_canonical_catalog(&mut conn).expect("catalog seed");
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

struct Fixture {
    pool: DbPool,
    applicant_id: Uuid,
    member_id: Uuid,
    unit_id: Uuid,
}

impl Fixture {
    async fn new() -> Self {
        let manager =
            AsyncDieselConnectionManager::<diesel_async::AsyncPgConnection>::new(database_url());
        let pool: DbPool = Pool::builder(manager).max_size(4).build().expect("pool");
        let mut conn = pool.get().await.expect("conn");

        let security = SecurityService::from_config(&test_config()).expect("security");
        let applicant_id = insert_user(&mut conn, &security).await;
        let member_id = insert_user(&mut conn, &security).await;

        let unit = diesel::insert_into(units::table)
            .values(&NewUnit {
                name: format!("Request Unit {}", Uuid::new_v4()),
                city: "Fortaleza".to_string(),
                state: "CE".to_string(),
                status: UnitStatus::Active,
            })
            .returning(backend::models::unit::Unit::as_returning())
            .get_result(&mut *conn)
            .await
            .expect("unit");

        // The member already holds a members row: the flow must refuse them.
        diesel::insert_into(backend::db::schema::members::table)
            .values(&backend::models::member::NewMember {
                user_id: member_id,
                unit_id: unit.id,
                membership_number: format!("M-{}", Uuid::new_v4()),
                status: backend::models::member::MemberStatus::Active,
                joined_at: Some(
                    time::Date::from_calendar_date(2026, time::Month::December, 31).expect("date"),
                ),
            })
            .execute(&mut *conn)
            .await
            .expect("member");

        Self {
            pool,
            applicant_id,
            member_id,
            unit_id: unit.id,
        }
    }

    /// A subject holding the given canonical role. The scope mirrors the
    /// canonical catalog: the admin domain roles are unscoped, the customer
    /// role is self scoped to `user`.
    async fn admin_subject(&self, role: &str, scope: Option<&str>) -> Uuid {
        let mut conn = self.pool.get().await.expect("conn");
        let user_id = insert_user(
            &mut conn,
            &SecurityService::from_config(&test_config()).expect("security"),
        )
        .await;
        // The optional scope filter must express the absent case as IS NULL,
        // the same rule the canonical catalog resolver applies.
        let mut role_query = roles::table
            .select(roles::id)
            .filter(roles::name.eq(role))
            .filter(roles::resource_id.is_null())
            .into_boxed();
        role_query = match scope {
            Some(value) => role_query.filter(roles::resource_type.eq(value)),
            None => role_query.filter(roles::resource_type.is_null()),
        };
        let role_id: Uuid = role_query
            .first(&mut *conn)
            .await
            .expect("canonical role lookup");
        diesel::insert_into(users_roles::table)
            .values((
                users_roles::user_id.eq(user_id),
                users_roles::role_id.eq(role_id),
            ))
            .execute(&mut *conn)
            .await
            .expect("role link");
        user_id
    }

    async fn cleanup(self) {
        let mut conn = self.pool.get().await.expect("conn");
        let _ = diesel::delete(
            backend::db::schema::membership_requests::table.filter(
                backend::db::schema::membership_requests::user_id
                    .eq_any(vec![self.applicant_id, self.member_id]),
            ),
        )
        .execute(&mut *conn)
        .await;
        let _ = diesel::delete(backend::db::schema::members::table.find(self.member_id))
            .execute(&mut *conn)
            .await;
        let _ = diesel::delete(units::table.find(self.unit_id))
            .execute(&mut *conn)
            .await;
        let _ = diesel::delete(
            users::table.filter(users::id.eq_any(vec![self.applicant_id, self.member_id])),
        )
        .execute(&mut *conn)
        .await;
    }
}

async fn insert_user(
    conn: &mut diesel_async::AsyncPgConnection,
    security: &SecurityService,
) -> Uuid {
    let email = format!("membership-req-{}@example.com", Uuid::new_v4());
    let protected = security.protect_email(&email).expect("protect");
    diesel::insert_into(users::table)
        .values((
            users::email_blind_index.eq(&protected.blind_index),
            users::email_encrypted.eq(&protected.encrypted),
            users::encryption_key_version.eq(protected.key_version),
            users::encrypted_password.eq("hash"),
            users::confirmed_at.eq(Some(time::OffsetDateTime::now_utc())),
        ))
        .returning(users::id)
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
                    .configure(portal_membership_controller::config),
            ),
        )
        .await
    }};
}

macro_rules! admin_app {
    ($pool:expr) => {{
        let container = web::Data::new(AppContainer::new($pool, redis_pool(), test_config()));
        test::init_service(
            App::new().app_data(container).service(
                web::scope("/admin")
                    .wrap(JwtAuth::new(JwtAuthConfig::new(vec![])))
                    .configure(membership_requests_controller::config),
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
async fn a_candidate_submits_and_the_administration_decides() {
    seed_catalog();
    let fixture = Fixture::new().await;
    let portal = portal_app!(fixture.pool.clone());
    let admin = admin_app!(fixture.pool.clone());
    let applicant = token_for(fixture.applicant_id);
    let admin_subject = fixture.admin_subject("admin", None).await;
    let admin_token = token_for(admin_subject);

    // The candidate submits an application for the unit.
    let submit = test::TestRequest::post()
        .uri("/portal/membership-requests")
        .insert_header(("authorization", format!("Bearer {applicant}")))
        .set_json(json!({
            "unit_id": fixture.unit_id,
            "full_name": "Maria Cooperada",
            "phone": "+55 85 90000-0000",
            "message": "Quero participar."
        }))
        .to_request();
    let (status, body) = json_body(test::call_service(&portal, submit).await).await;
    assert_eq!(status, StatusCode::CREATED, "submit body: {body}");
    assert_eq!(body["status"], "Pending");
    assert_eq!(body["user_id"], fixture.applicant_id.to_string());
    let request_id = body["id"].as_str().expect("request id").to_string();

    // The candidate sees their own application in the list.
    let mine = test::TestRequest::get()
        .uri("/portal/membership-requests")
        .insert_header(("authorization", format!("Bearer {applicant}")))
        .to_request();
    let (status, body) = json_body(test::call_service(&portal, mine).await).await;
    assert_eq!(status, StatusCode::OK);
    let items = body.as_array().expect("array");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["id"], request_id);

    // A second pending application is refused.
    let duplicate = test::TestRequest::post()
        .uri("/portal/membership-requests")
        .insert_header(("authorization", format!("Bearer {applicant}")))
        .set_json(json!({ "unit_id": fixture.unit_id, "full_name": "Maria" }))
        .to_request();
    let (status, _) = json_body(test::call_service(&portal, duplicate).await).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // An existing member does not apply.
    let member_token = token_for(fixture.member_id);
    let member_submit = test::TestRequest::post()
        .uri("/portal/membership-requests")
        .insert_header(("authorization", format!("Bearer {member_token}")))
        .set_json(json!({ "unit_id": fixture.unit_id, "full_name": "Ja Sou" }))
        .to_request();
    let (status, _) = json_body(test::call_service(&portal, member_submit).await).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // The administration approves: the decision stamps reviewer and time.
    let approve = test::TestRequest::post()
        .uri(&format!("/admin/membership-requests/{request_id}/approve"))
        .insert_header(("authorization", format!("Bearer {admin_token}")))
        .to_request();
    let (status, body) = json_body(test::call_service(&admin, approve).await).await;
    assert_eq!(status, StatusCode::OK, "approve body: {body}");
    assert_eq!(body["status"], "Approved");
    assert_eq!(body["reviewed_by"], admin_subject.to_string());
    assert!(body["reviewed_at"].is_string());

    // A second decision on the decided request is refused.
    let again = test::TestRequest::post()
        .uri(&format!("/admin/membership-requests/{request_id}/reject"))
        .insert_header(("authorization", format!("Bearer {admin_token}")))
        .set_json(json!({ "reason": "tardia" }))
        .to_request();
    let (status, _) = json_body(test::call_service(&admin, again).await).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // A new application is rejected with the reason recorded.
    let submit_again = test::TestRequest::post()
        .uri("/portal/membership-requests")
        .insert_header(("authorization", format!("Bearer {applicant}")))
        .set_json(json!({ "unit_id": fixture.unit_id, "full_name": "Maria Cooperada" }))
        .to_request();
    let (status, body) = json_body(test::call_service(&portal, submit_again).await).await;
    assert_eq!(
        status,
        StatusCode::CREATED,
        "second submit: {status} {body}"
    );
    let second_id = body["id"].as_str().expect("second id").to_string();

    let reject = test::TestRequest::post()
        .uri(&format!("/admin/membership-requests/{second_id}/reject"))
        .insert_header(("authorization", format!("Bearer {admin_token}")))
        .set_json(json!({ "reason": "Vaga encerrada nesta unidade." }))
        .to_request();
    let (status, body) = json_body(test::call_service(&admin, reject).await).await;
    assert_eq!(status, StatusCode::OK, "reject body: {body}");
    assert_eq!(body["status"], "Rejected");
    assert_eq!(body["rejection_reason"], "Vaga encerrada nesta unidade.");

    // The admin list exposes both decided rows.
    let list = test::TestRequest::get()
        .uri("/admin/membership-requests")
        .insert_header(("authorization", format!("Bearer {admin_token}")))
        .to_request();
    let (status, body) = json_body(test::call_service(&admin, list).await).await;
    assert_eq!(status, StatusCode::OK);
    let items = body["data"].as_array().expect("data array");
    let listed_ids: Vec<&str> = items
        .iter()
        .filter_map(|item| item["id"].as_str())
        .collect();
    assert!(
        listed_ids.contains(&request_id.as_str()),
        "the approved row is listed"
    );
    assert!(
        listed_ids.contains(&second_id.as_str()),
        "the rejected row is listed"
    );

    fixture.cleanup().await;
}

#[actix_web::test]
async fn refuses_blank_name_and_over_length_reason_at_the_boundary() {
    seed_catalog();
    let fixture = Fixture::new().await;
    let portal = portal_app!(fixture.pool.clone());
    let applicant = token_for(fixture.applicant_id);

    // A blank full name is refused instead of being stored as empty.
    let blank = test::TestRequest::post()
        .uri("/portal/membership-requests")
        .insert_header(("authorization", format!("Bearer {applicant}")))
        .set_json(json!({
            "unit_id": fixture.unit_id,
            "full_name": "   ",
            "phone": "+55 85 90000-0000"
        }))
        .to_request();
    let (status, body) = json_body(test::call_service(&portal, blank).await).await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "blank name body: {body}"
    );

    // An over-length full name is refused instead of hitting the column limit.
    let long_name = test::TestRequest::post()
        .uri("/portal/membership-requests")
        .insert_header(("authorization", format!("Bearer {applicant}")))
        .set_json(json!({
            "unit_id": fixture.unit_id,
            "full_name": "x".repeat(121)
        }))
        .to_request();
    let (status, body) = json_body(test::call_service(&portal, long_name).await).await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "long name body: {body}"
    );

    // A valid application is created, so the rejection path can be exercised.
    let valid = test::TestRequest::post()
        .uri("/portal/membership-requests")
        .insert_header(("authorization", format!("Bearer {applicant}")))
        .set_json(json!({
            "unit_id": fixture.unit_id,
            "full_name": "Maria Cooperada"
        }))
        .to_request();
    let (status, body) = json_body(test::call_service(&portal, valid).await).await;
    assert_eq!(
        status,
        StatusCode::CREATED,
        "valid submit body: {status} {body}"
    );
    let request_id = body["id"].as_str().expect("request id").to_string();

    // An over-length rejection reason is refused instead of surfacing a 500.
    let admin = admin_app!(fixture.pool.clone());
    let admin_subject = fixture.admin_subject("admin", None).await;
    let admin_token = token_for(admin_subject);
    let reject = test::TestRequest::post()
        .uri(&format!("/admin/membership-requests/{request_id}/reject"))
        .insert_header(("authorization", format!("Bearer {admin_token}")))
        .set_json(json!({ "reason": "y".repeat(256) }))
        .to_request();
    let (status, body) = json_body(test::call_service(&admin, reject).await).await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "long reason body: {body}"
    );

    fixture.cleanup().await;
}

#[actix_web::test]
async fn a_subject_without_the_members_authority_is_refused() {
    seed_catalog();
    let fixture = Fixture::new().await;
    let admin = admin_app!(fixture.pool.clone());
    // The customer role carries no admin grants at all.
    let outsider = fixture.admin_subject("customer", Some("user")).await;
    let token = token_for(outsider);

    let list = test::TestRequest::get()
        .uri("/admin/membership-requests")
        .insert_header(("authorization", format!("Bearer {token}")))
        .to_request();
    let result = test::try_call_service(&admin, list).await;
    let status = match result {
        Ok(response) => response.status(),
        Err(error) => error.as_response_error().status_code(),
    };
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Clean up the outsider subject too.
    let mut conn = fixture.pool.get().await.expect("conn");
    let _ = diesel::delete(users_roles::table.filter(users_roles::user_id.eq(outsider)))
        .execute(&mut *conn)
        .await;
    let _ = diesel::delete(users::table.find(outsider))
        .execute(&mut *conn)
        .await;

    fixture.cleanup().await;
}

#[actix_web::test]
async fn the_portal_scope_stays_closed_without_a_token() {
    let fixture = Fixture::new().await;
    let portal = portal_app!(fixture.pool.clone());

    let result = test::try_call_service(
        &portal,
        test::TestRequest::post()
            .uri("/portal/membership-requests")
            .set_json(json!({ "unit_id": fixture.unit_id, "full_name": "X" }))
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
