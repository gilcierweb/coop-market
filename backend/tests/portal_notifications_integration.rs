//! HTTP integration tests for the member portal notification endpoints.
//!
//! The portal scope must only ever expose the caller's own notifications and
//! only let the owner mark one as read.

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
use backend::controllers::portal_notifications_controller;
use backend::middleware::auth::{JwtAuth, JwtAuthConfig, create_token};
use backend::middleware::csrf_protection::CsrfProtection;
use backend::models::notification::{
    NewNotification, NotificationChannel, NotificationKind, NotificationStatus,
};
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
    other_user_id: Uuid,
}

impl PortalFixture {
    async fn new() -> Self {
        let manager =
            AsyncDieselConnectionManager::<diesel_async::AsyncPgConnection>::new(database_url());
        let pool: DbPool = Pool::builder(manager).max_size(4).build().expect("pool");
        let mut conn = pool.get().await.expect("conn");

        let security = SecurityService::from_config(&test_config()).expect("security");
        let user_id = insert_user(&mut conn, &security, "portal-notif").await;
        let other_user_id = insert_user(&mut conn, &security, "portal-notif-other").await;

        Self {
            pool,
            user_id,
            other_user_id,
        }
    }

    async fn seed_notification(&self, user_id: Uuid, title: &str) -> Uuid {
        let mut conn = self.pool.get().await.expect("conn");
        diesel::insert_into(backend::db::schema::notifications::table)
            .values(&NewNotification {
                user_id,
                channel: NotificationChannel::Email,
                kind: NotificationKind::OrderStatus,
                status: NotificationStatus::Sent,
                title: title.to_string(),
                body: "body".to_string(),
                sent_at: Some(time::OffsetDateTime::now_utc()),
                read_at: None,
            })
            .returning(backend::models::notification::Notification::as_returning())
            .get_result(&mut *conn)
            .await
            .expect("notification")
            .id
    }

    async fn cleanup(self) {
        let mut conn = self.pool.get().await.expect("conn");
        let _ = diesel::delete(
            backend::db::schema::notifications::table.filter(
                backend::db::schema::notifications::user_id
                    .eq_any(vec![self.user_id, self.other_user_id]),
            ),
        )
        .execute(&mut *conn)
        .await;
        let _ =
            diesel::delete(backend::db::schema::users::table.filter(
                backend::db::schema::users::id.eq_any(vec![self.user_id, self.other_user_id]),
            ))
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
                    .configure(portal_notifications_controller::config),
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
async fn portal_notification_lifecycle_over_http() {
    let fixture = PortalFixture::new().await;
    let app = portal_app!(fixture.pool.clone());
    let token = token_for(fixture.user_id);

    let mine = fixture.seed_notification(fixture.user_id, "Mine").await;
    let theirs = fixture
        .seed_notification(fixture.other_user_id, "Theirs")
        .await;

    // The list only carries the caller's own notifications.
    let list = test::TestRequest::get()
        .uri("/portal/notifications")
        .insert_header(("authorization", format!("Bearer {token}")))
        .to_request();
    let (status, body) = json_body(test::call_service(&app, list).await).await;
    assert_eq!(status, StatusCode::OK, "list body: {body}");
    let items = body.as_array().expect("array");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["id"], mine.to_string());
    assert_eq!(items[0]["title"], "Mine");

    // The owner marks it read.
    let read = test::TestRequest::post()
        .uri(&format!("/portal/notifications/{mine}/read"))
        .insert_header(("authorization", format!("Bearer {token}")))
        .to_request();
    let (status, body) = json_body(test::call_service(&app, read).await).await;
    assert_eq!(status, StatusCode::OK, "read body: {body}");
    assert_eq!(body["status"], "Read");
    assert!(body["read_at"].is_string());

    // The stored row carries the Read status.
    let mut conn = fixture.pool.get().await.expect("conn");
    let stored: i16 = backend::db::schema::notifications::table
        .filter(backend::db::schema::notifications::id.eq(mine))
        .select(backend::db::schema::notifications::status)
        .first(&mut *conn)
        .await
        .expect("stored status");
    assert_eq!(stored, NotificationStatus::Read.as_i16());

    // Reading another member's notification does not reveal that it exists.
    let stolen = test::TestRequest::post()
        .uri(&format!("/portal/notifications/{theirs}/read"))
        .insert_header(("authorization", format!("Bearer {token}")))
        .to_request();
    let (status, _) = json_body(test::call_service(&app, stolen).await).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Without a token the scope stays closed. The extractor error surfaces as
    // a service error, so use try_call_service like the orders suite.
    let anonymous = test::TestRequest::get()
        .uri("/portal/notifications")
        .to_request();
    let status = match test::try_call_service(&app, anonymous).await {
        Ok(response) => response.status(),
        Err(error) => error.as_response_error().status_code(),
    };
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    fixture.cleanup().await;
}
