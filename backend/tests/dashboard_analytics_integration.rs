//! Integration tests for the dashboard analytics endpoints (server-side
//! aggregations behind the admin and member dashboards).
//!
//! The aggregations run in `DashboardAnalyticsService`; these tests drive the
//! real router and assert the wire shape: zero-filled day and month windows,
//! the revenue rule (confirmed and picked-up orders only), cancelled orders
//! excluded from the member monthly totals, the status distributions, and the
//! credit balance fold including the opening balance from entries older than
//! the window.

use actix_web::http::StatusCode;
use actix_web::{App, test, web};
use deadpool::managed::Pool;
use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use diesel_async::pooled_connection::AsyncDieselConnectionManager;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use backend::config::test_config::test_config;
use backend::controllers::{
    members_controller, orders_controller, portal_member_controller, portal_orders_controller,
};
use backend::db::schema::{financial_entries, members, orders, roles, units, users, users_roles};
use backend::middleware::auth::{JwtAuth, JwtAuthConfig, create_token};
use backend::models::financial_entry::{FinancialEntryType, NewFinancialEntry};
use backend::models::member::{MemberStatus, NewMember};
use backend::models::order::{OrderPaymentMethod, OrderStatus};
use backend::models::unit::{NewUnit, UnitStatus};
use backend::repositories::AppContainer;
use backend::security::SecurityService;
use backend::services::rbac_catalog_service;

type TestDbPool = Pool<AsyncDieselConnectionManager<diesel_async::AsyncPgConnection>>;

fn database_url() -> String {
    std::env::var("DATABASE_URL_TEST")
        .unwrap_or_else(|_| "postgres://postgres:gil123@localhost:5432/test_db".to_string())
}

fn redis_pool() -> deadpool_redis::Pool {
    let url =
        std::env::var("REDIS_URL_TEST").unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string());
    let mut config = deadpool_redis::Config::from_url(&url);
    config.pool = Some(deadpool_redis::PoolConfig::new(5));
    config
        .create_pool(Some(deadpool_redis::Runtime::Tokio1))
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

static CATALOG_SEED_MUTEX: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn seed_catalog() {
    let _guard = CATALOG_SEED_MUTEX
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let mut conn =
        diesel::PgConnection::establish(&database_url()).expect("connect for the catalog seed");
    rbac_catalog_service::ensure_canonical_catalog(&mut conn).expect("catalog seed");
}

async fn insert_user(
    conn: &mut diesel_async::AsyncPgConnection,
    security: &SecurityService,
    prefix: &str,
) -> Uuid {
    let email = format!("{prefix}-{}@example.com", Uuid::new_v4());
    let protected = security.protect_email(&email).expect("protect");
    diesel::insert_into(users::table)
        .values((
            users::email_blind_index.eq(&protected.blind_index),
            users::email_encrypted.eq(&protected.encrypted),
            users::encryption_key_version.eq(protected.key_version),
            users::encrypted_password.eq("hash"),
            users::confirmed_at.eq(Some(OffsetDateTime::now_utc())),
        ))
        .returning(users::id)
        .get_result(conn)
        .await
        .expect("user")
}

struct Fixture {
    pool: TestDbPool,
    unit_id: Uuid,
    member_active: Uuid,
    member_suspended: Uuid,
    member_active_two: Uuid,
    member_user: Uuid,
    user_ids: Vec<Uuid>,
}

impl Fixture {
    async fn new() -> Self {
        let manager =
            AsyncDieselConnectionManager::<diesel_async::AsyncPgConnection>::new(database_url());
        let pool: TestDbPool = Pool::builder(manager).max_size(4).build().expect("pool");
        let mut conn = pool.get().await.expect("conn");
        let security = SecurityService::from_config(&test_config()).expect("security");
        let user_a = insert_user(&mut conn, &security, "analytics-a").await;
        let user_b = insert_user(&mut conn, &security, "analytics-b").await;
        let user_c = insert_user(&mut conn, &security, "analytics-c").await;

        let unit_id: Uuid = diesel::insert_into(units::table)
            .values(&NewUnit {
                name: format!("Analytics Unit {}", Uuid::new_v4()),
                city: "Fortaleza".to_string(),
                state: "CE".to_string(),
                status: UnitStatus::Active,
            })
            .returning(units::id)
            .get_result(&mut conn)
            .await
            .expect("unit");

        let member_active = insert_member(&mut conn, user_a, unit_id, MemberStatus::Active).await;
        let member_suspended =
            insert_member(&mut conn, user_b, unit_id, MemberStatus::Suspended).await;
        let member_active_two =
            insert_member(&mut conn, user_c, unit_id, MemberStatus::Active).await;

        Self {
            pool,
            unit_id,
            member_active,
            member_suspended,
            member_active_two,
            member_user: user_a,
            user_ids: vec![user_a, user_b, user_c],
        }
    }

    /// Inserts an order with an explicit created_at so the day and month
    /// buckets land where the test expects, whatever day the suite runs on.
    async fn seed_order(
        &self,
        member_id: Uuid,
        status: OrderStatus,
        total_cents: i64,
        created_at: OffsetDateTime,
    ) {
        let mut conn = self.pool.get().await.expect("conn");
        diesel::insert_into(orders::table)
            .values((
                orders::member_id.eq(member_id),
                orders::unit_id.eq(self.unit_id),
                orders::status.eq(status),
                orders::payment_method.eq(OrderPaymentMethod::Upfront),
                orders::total_amount_cents.eq(total_cents),
                orders::pickup_code.eq(format!(
                    "P{}",
                    &Uuid::new_v4().as_simple().to_string()[..11]
                )),
                orders::created_at.eq(created_at),
                orders::updated_at.eq(created_at),
            ))
            .execute(&mut conn)
            .await
            .expect("order");
    }

    async fn seed_entry(
        &self,
        member_id: Uuid,
        entry_type: FinancialEntryType,
        amount_cents: i64,
        created_at: OffsetDateTime,
    ) {
        let mut conn = self.pool.get().await.expect("conn");
        let entry_id: Uuid = diesel::insert_into(financial_entries::table)
            .values(&NewFinancialEntry {
                member_id,
                order_id: None,
                payment_id: None,
                surplus_id: None,
                reverses_entry_id: None,
                entry_type,
                amount_cents,
                reference_note: None,
                created_by: self.user_ids[0],
            })
            .returning(financial_entries::id)
            .get_result(&mut conn)
            .await
            .expect("entry");
        diesel::update(financial_entries::table.find(entry_id))
            .set(financial_entries::created_at.eq(created_at))
            .execute(&mut conn)
            .await
            .expect("entry timestamp");
    }

    async fn cleanup(self) {
        let mut conn = self.pool.get().await.expect("conn");
        let member_ids = vec![
            self.member_active,
            self.member_suspended,
            self.member_active_two,
        ];
        let _ = diesel::delete(orders::table.filter(orders::member_id.eq_any(&member_ids)))
            .execute(&mut conn)
            .await;
        let _ = diesel::delete(
            financial_entries::table.filter(financial_entries::member_id.eq_any(&member_ids)),
        )
        .execute(&mut conn)
        .await;
        let _ = diesel::delete(members::table.filter(members::unit_id.eq(self.unit_id)))
            .execute(&mut conn)
            .await;
        let _ = diesel::delete(units::table.find(self.unit_id))
            .execute(&mut conn)
            .await;
        let _ = diesel::delete(users::table.filter(users::id.eq_any(&self.user_ids)))
            .execute(&mut conn)
            .await;
    }
}

async fn insert_member(
    conn: &mut diesel_async::AsyncPgConnection,
    user_id: Uuid,
    unit_id: Uuid,
    status: MemberStatus,
) -> Uuid {
    diesel::insert_into(members::table)
        .values(&NewMember {
            user_id,
            unit_id,
            membership_number: format!("M-{}", Uuid::new_v4()),
            status,
            joined_at: Some(
                time::Date::from_calendar_date(2026, time::Month::December, 1).expect("date"),
            ),
        })
        .returning(members::id)
        .get_result(conn)
        .await
        .expect("member")
}

// An admin subject: the canonical admin role carries the Orders and Members
// read authorities the analytics endpoints check.
async fn admin_subject(pool: &TestDbPool) -> Uuid {
    let mut conn = pool.get().await.expect("conn");
    let security = SecurityService::from_config(&test_config()).expect("security");
    let user_id = insert_user(&mut conn, &security, "analytics-admin").await;
    let role_id: Uuid = roles::table
        .select(roles::id)
        .filter(roles::name.eq("admin"))
        .filter(roles::resource_type.is_null())
        .first(&mut conn)
        .await
        .expect("admin role lookup");
    diesel::insert_into(users_roles::table)
        .values((
            users_roles::user_id.eq(user_id),
            users_roles::role_id.eq(role_id),
        ))
        .execute(&mut conn)
        .await
        .expect("role link");
    user_id
}

macro_rules! admin_app {
    ($pool:expr) => {{
        let container = web::Data::new(AppContainer::new($pool, redis_pool(), test_config()));
        test::init_service(
            App::new().app_data(container).service(
                web::scope("/admin")
                    .wrap(JwtAuth::new(JwtAuthConfig::new(vec![])))
                    .configure(orders_controller::config)
                    .configure(members_controller::config),
            ),
        )
        .await
    }};
}

macro_rules! portal_app {
    ($pool:expr) => {{
        let container = web::Data::new(AppContainer::new($pool, redis_pool(), test_config()));
        test::init_service(
            App::new().app_data(container).service(
                web::scope("/portal")
                    .wrap(backend::middleware::csrf_protection::CsrfProtection::new(
                        vec![],
                    ))
                    .wrap(JwtAuth::new(JwtAuthConfig::new(vec![])))
                    .configure(portal_orders_controller::config)
                    .configure(portal_member_controller::config),
            ),
        )
        .await
    }};
}

async fn json_body(response: actix_web::dev::ServiceResponse) -> (StatusCode, serde_json::Value) {
    let status = response.status();
    let bytes = actix_web::body::to_bytes(response.into_body())
        .await
        .expect("body");
    let body = serde_json::from_slice(&bytes).unwrap_or_else(|error| {
        panic!(
            "json: {error}; status: {status}; body: {}",
            String::from_utf8_lossy(&bytes)
        )
    });
    (status, body)
}

fn utc_midnight(value: OffsetDateTime) -> OffsetDateTime {
    value.date().midnight().assume_offset(time::UtcOffset::UTC)
}

fn day_key(value: OffsetDateTime) -> String {
    utc_midnight(value).date().to_string()
}

#[actix_web::test]
async fn admin_orders_analytics_buckets_days_and_applies_the_revenue_rule() {
    seed_catalog();
    let fixture = Fixture::new().await;
    let now = OffsetDateTime::now_utc();
    let today = utc_midnight(now);
    let yesterday = today.saturating_sub(Duration::days(1));

    fixture
        .seed_order(fixture.member_active, OrderStatus::Confirmed, 5_000, now)
        .await;
    fixture
        .seed_order(fixture.member_active, OrderStatus::Open, 3_000, now)
        .await;
    fixture
        .seed_order(
            fixture.member_active,
            OrderStatus::PickedUp,
            2_000,
            yesterday,
        )
        .await;
    fixture
        .seed_order(
            fixture.member_active,
            OrderStatus::Cancelled,
            9_999,
            today.saturating_sub(Duration::days(3)),
        )
        .await;

    let admin = admin_subject(&fixture.pool).await;
    let token = token_for(admin);
    let app = admin_app!(fixture.pool.clone());

    let request = actix_web::test::TestRequest::get()
        .uri("/admin/orders/analytics?window_days=30")
        .insert_header(("authorization", format!("Bearer {token}")))
        .to_request();
    let (status, body) = json_body(actix_web::test::call_service(&app, request).await).await;
    assert_eq!(status, StatusCode::OK, "analytics body: {body}");

    // The window is zero-filled: 30 days, only yesterday and today carry counts.
    let per_day = body["orders_per_day"].as_array().expect("orders_per_day");
    assert_eq!(per_day.len(), 30);
    let today_entry = per_day
        .iter()
        .find(|entry| entry["date"] == serde_json::json!(day_key(now)))
        .expect("today in the window");
    assert_eq!(today_entry["count"], 2);
    let yesterday_entry = per_day
        .iter()
        .find(|entry| entry["date"] == serde_json::json!(day_key(yesterday)))
        .expect("yesterday in the window");
    assert_eq!(yesterday_entry["count"], 1);
    // Three of the 30 days carry orders (today, yesterday, and the cancelled
    // one three days ago: placement activity keeps every order).
    let zero_days = per_day.iter().filter(|entry| entry["count"] == 0).count();
    assert_eq!(zero_days, 27);

    // Revenue counts confirmed and picked-up orders only: the open order is
    // an unpaid commitment and the cancelled one never became revenue.
    let revenue = body["revenue_per_day"].as_array().expect("revenue_per_day");
    let today_revenue = revenue
        .iter()
        .find(|entry| entry["date"] == serde_json::json!(day_key(now)))
        .expect("today revenue");
    assert_eq!(today_revenue["revenue_cents"], 5_000);
    let yesterday_revenue = revenue
        .iter()
        .find(|entry| entry["date"] == serde_json::json!(day_key(yesterday)))
        .expect("yesterday revenue");
    assert_eq!(yesterday_revenue["revenue_cents"], 2_000);

    // Ground truth straight from the table: the all-time distribution must
    // report exactly what the orders table holds, whatever other suites left
    // behind.
    let mut conn = fixture.pool.get().await.expect("conn");
    let expected: Vec<(OrderStatus, i64)> = orders::table
        .group_by(orders::status)
        .select((orders::status, diesel::dsl::count(orders::id)))
        .load::<(OrderStatus, i64)>(&mut conn)
        .await
        .expect("orders by status");

    let by_status = body["orders_by_status"]
        .as_array()
        .expect("orders_by_status");
    assert_eq!(by_status.len(), expected.len());
    for entry in by_status {
        let status = entry["status"].as_str().expect("status");
        // The wire shape is the variant name; deserialize is its exact
        // inverse (OrderStatus::parse matches the lowercase labels instead).
        let parsed: OrderStatus = serde_json::from_value(serde_json::json!(status))
            .unwrap_or_else(|_| panic!("unknown status in the response: {status}"));
        let expected_count = expected
            .iter()
            .find(|(row_status, _)| *row_status == parsed)
            .map(|(_, row_count)| *row_count)
            .expect("status present in the ground truth");
        assert_eq!(
            entry["count"].as_i64().expect("count"),
            expected_count,
            "status {status}"
        );
    }

    fixture.cleanup().await;
}

#[actix_web::test]
async fn admin_members_analytics_counts_by_status() {
    seed_catalog();
    let fixture = Fixture::new().await;
    let admin = admin_subject(&fixture.pool).await;
    let token = token_for(admin);
    let app = admin_app!(fixture.pool.clone());

    let request = actix_web::test::TestRequest::get()
        .uri("/admin/members/analytics")
        .insert_header(("authorization", format!("Bearer {token}")))
        .to_request();
    let (status, body) = json_body(actix_web::test::call_service(&app, request).await).await;
    assert_eq!(status, StatusCode::OK, "members analytics body: {body}");

    // Ground truth straight from the table: the endpoint must report exactly
    // what the members table holds, whatever other suites left behind.
    let mut conn = fixture.pool.get().await.expect("conn");
    let expected_active: i64 = members::table
        .filter(members::status.eq(MemberStatus::Active))
        .count()
        .get_result(&mut conn)
        .await
        .expect("active count");
    let expected_suspended: i64 = members::table
        .filter(members::status.eq(MemberStatus::Suspended))
        .count()
        .get_result(&mut conn)
        .await
        .expect("suspended count");

    let counts = body.as_array().expect("counts array");
    let active = counts
        .iter()
        .find(|entry| entry["status"] == serde_json::json!("Active"))
        .expect("active entry");
    assert_eq!(active["count"], expected_active);
    let suspended = counts
        .iter()
        .find(|entry| entry["status"] == serde_json::json!("Suspended"))
        .expect("suspended entry");
    assert_eq!(suspended["count"], expected_suspended);

    fixture.cleanup().await;
}

#[actix_web::test]
async fn portal_orders_analytics_buckets_months_and_excludes_cancelled() {
    let fixture = Fixture::new().await;
    let now = OffsetDateTime::now_utc();
    // The last day of the previous month: any instant there lands in the
    // previous month bucket whatever day the suite runs on.
    let this_month_start =
        time::Date::from_calendar_date(now.year(), now.month(), 1).expect("month start");
    let previous_month = this_month_start
        .midnight()
        .assume_offset(time::UtcOffset::UTC)
        .saturating_sub(Duration::days(1));

    fixture
        .seed_order(fixture.member_active, OrderStatus::Confirmed, 4_000, now)
        .await;
    fixture
        .seed_order(
            fixture.member_active,
            OrderStatus::Cancelled,
            7_777,
            now.saturating_sub(Duration::hours(1)),
        )
        .await;
    fixture
        .seed_order(
            fixture.member_active,
            OrderStatus::PickedUp,
            1_500,
            previous_month,
        )
        .await;
    // Another member's order must never leak into the caller's analytics.
    fixture
        .seed_order(
            fixture.member_active_two,
            OrderStatus::Confirmed,
            8_888,
            now,
        )
        .await;

    let token = token_for(fixture.member_user);
    let app = portal_app!(fixture.pool.clone());

    let request = actix_web::test::TestRequest::get()
        .uri("/portal/orders/analytics")
        .insert_header(("authorization", format!("Bearer {token}")))
        .to_request();
    let (status, body) = json_body(actix_web::test::call_service(&app, request).await).await;
    assert_eq!(status, StatusCode::OK, "portal analytics body: {body}");

    let per_month = body["orders_per_month"]
        .as_array()
        .expect("orders_per_month");
    assert_eq!(per_month.len(), 6);
    let this_month_label = now.date().to_string();
    let this_month = per_month
        .iter()
        .find(|entry| {
            entry["month"]
                .as_str()
                .map(|month| month.starts_with(&this_month_label[..7]))
                .unwrap_or(false)
        })
        .expect("current month in the window");
    // The cancelled order is excluded from the monthly totals.
    assert_eq!(this_month["total_cents"], 4_000);
    assert_eq!(this_month["count"], 1);

    let previous_month_label = previous_month.date().to_string();
    let previous = per_month
        .iter()
        .find(|entry| {
            entry["month"]
                .as_str()
                .map(|month| month.starts_with(&previous_month_label[..7]))
                .unwrap_or(false)
        })
        .expect("previous month in the window");
    assert_eq!(previous["total_cents"], 1_500);
    assert_eq!(previous["count"], 1);

    // The all-time distribution includes the cancelled order and stays scoped
    // to the caller.
    let by_status = body["orders_by_status"]
        .as_array()
        .expect("orders_by_status");
    let total: i64 = by_status
        .iter()
        .map(|entry| entry["count"].as_i64().expect("count"))
        .sum();
    assert_eq!(total, 3);

    fixture.cleanup().await;
}

#[actix_web::test]
async fn credit_balance_history_folds_the_opening_balance() {
    let fixture = Fixture::new().await;
    let now = OffsetDateTime::now_utc();
    // 200 days is older than any 6-month window, whatever day the suite runs.
    let before_window = now.saturating_sub(Duration::days(200));

    // A purchase debit before the window: the opening balance is -3000.
    fixture
        .seed_entry(
            fixture.member_active,
            FinancialEntryType::PurchaseDebit,
            3_000,
            before_window,
        )
        .await;
    // A payment credit inside the window lands on today's point.
    fixture
        .seed_entry(
            fixture.member_active,
            FinancialEntryType::PaymentCredit,
            1_000,
            now,
        )
        .await;

    let token = token_for(fixture.member_user);
    let app = portal_app!(fixture.pool.clone());

    let request = actix_web::test::TestRequest::get()
        .uri("/portal/credit/balance-history")
        .insert_header(("authorization", format!("Bearer {token}")))
        .to_request();
    let (status, body) = json_body(actix_web::test::call_service(&app, request).await).await;
    assert_eq!(status, StatusCode::OK, "balance history body: {body}");

    let points = body.as_array().expect("points array");
    assert!(
        points.len() > 150,
        "six months of daily points: {}",
        points.len()
    );
    // Every day before today carries the opening balance; today's point adds
    // the credit.
    let before_today: Vec<&serde_json::Value> = points[..points.len() - 1]
        .iter()
        .filter(|point| point["balance_cents"] != serde_json::json!(-3_000))
        .collect();
    assert!(
        before_today.is_empty(),
        "days before the credit must carry the opening balance"
    );
    let last = points.last().expect("last point");
    assert_eq!(last["balance_cents"], -2_000);
    assert_eq!(last["date"].as_str().expect("date"), now.date().to_string());

    fixture.cleanup().await;
}
