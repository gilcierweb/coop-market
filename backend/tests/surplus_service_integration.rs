//! Integration tests for SurplusService::calculate_distribution (slice 3.2).
//!
//! The rateio math itself is unit-tested inside the service. These tests prove
//! the database wiring: only active members of the unit share, the weight comes
//! from the criterion in play (purchase debits moved in the period, or paid
//! capital shares), and the shares sum exactly to the surplus total.

use deadpool::managed::Pool;
use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use diesel_async::pooled_connection::AsyncDieselConnectionManager;
use time::{Date, Month, OffsetDateTime};
use uuid::Uuid;

use backend::DBPool;
use backend::config::test_config::test_config;
use backend::db::schema::{
    capital_shares, credit_ledgers, financial_entries, members, surplus_distributions, surpluses,
    units, users,
};
use backend::models::capital_share::{CapitalSharePaymentStatus, NewCapitalShare};
use backend::models::credit_ledger::NewCreditLedger;
use backend::models::financial_entry::{FinancialEntryType, NewFinancialEntry};
use backend::models::member::{MemberStatus, NewMember};
use backend::models::surplus::{DistributionCriteria, NewSurplus, Surplus, SurplusStatus};
use backend::models::unit::{NewUnit, UnitStatus};
use backend::security::SecurityService;
use backend::services::rbac_catalog_service;
use backend::services::surplus_service::SurplusService;

use actix_web::http::StatusCode;
use actix_web::{App, test, web};
use deadpool_redis::{Config as RedisConfig, Runtime};
use serde_json::{Value, json};

use backend::controllers::surpluses_controller;
use backend::db::schema::{roles, users_roles};
use backend::middleware::auth::{JwtAuth, JwtAuthConfig, create_token};
use backend::repositories::AppContainer;

fn database_url() -> String {
    std::env::var("DATABASE_URL_TEST")
        .unwrap_or_else(|_| "postgres://postgres:gil123@localhost:5432/test_db".to_string())
}

fn test_pool() -> DBPool {
    let manager =
        AsyncDieselConnectionManager::<diesel_async::AsyncPgConnection>::new(database_url());
    Pool::builder(manager).max_size(4).build().expect("pool")
}

// A period wide enough to contain "now", so the seeded entries (whose
// created_at defaults to NOW()) fall inside it.
fn wide_period() -> (Date, Date) {
    (
        Date::from_calendar_date(2020, Month::January, 1).expect("date"),
        Date::from_calendar_date(2030, Month::January, 1).expect("date"),
    )
}

async fn insert_user(
    conn: &mut diesel_async::AsyncPgConnection,
    security: &SecurityService,
) -> Uuid {
    let email = format!("surplus-{}@example.com", Uuid::new_v4());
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

async fn insert_member(
    conn: &mut diesel_async::AsyncPgConnection,
    user_id: Uuid,
    unit_id: Uuid,
    status: MemberStatus,
) -> Uuid {
    let joined = Date::from_calendar_date(2026, Month::January, 1).expect("date");
    diesel::insert_into(members::table)
        .values(&NewMember {
            user_id,
            unit_id,
            membership_number: format!("M-{}", Uuid::new_v4()),
            status,
            joined_at: Some(joined),
        })
        .returning(members::id)
        .get_result(conn)
        .await
        .expect("member")
}

/// One unit with two active members (a, c) and one suspended member (b), each
/// with its own user, ready to receive criterion data.
struct Fixture {
    pool: DBPool,
    unit_id: Uuid,
    member_a: Uuid,
    member_b: Uuid,
    member_c: Uuid,
    user_ids: Vec<Uuid>,
}

impl Fixture {
    async fn new() -> Self {
        let pool = test_pool();
        let mut conn = pool.get().await.expect("conn");
        let security = SecurityService::from_config(&test_config()).expect("security");
        let user_a = insert_user(&mut conn, &security).await;
        let user_b = insert_user(&mut conn, &security).await;
        let user_c = insert_user(&mut conn, &security).await;

        let unit_id: Uuid = diesel::insert_into(units::table)
            .values(&NewUnit {
                name: format!("Surplus Unit {}", Uuid::new_v4()),
                city: "Fortaleza".to_string(),
                state: "CE".to_string(),
                status: UnitStatus::Active,
            })
            .returning(units::id)
            .get_result(&mut conn)
            .await
            .expect("unit");

        let member_a = insert_member(&mut conn, user_a, unit_id, MemberStatus::Active).await;
        let member_b = insert_member(&mut conn, user_b, unit_id, MemberStatus::Suspended).await;
        let member_c = insert_member(&mut conn, user_c, unit_id, MemberStatus::Active).await;

        Self {
            pool,
            unit_id,
            member_a,
            member_b,
            member_c,
            user_ids: vec![user_a, user_b, user_c],
        }
    }

    async fn seed_purchase_debit(&self, member_id: Uuid, amount_cents: i64) {
        let mut conn = self.pool.get().await.expect("conn");
        diesel::insert_into(financial_entries::table)
            .values(&NewFinancialEntry {
                member_id,
                order_id: None,
                payment_id: None,
                surplus_id: None,
                reverses_entry_id: None,
                entry_type: FinancialEntryType::PurchaseDebit,
                amount_cents,
                reference_note: None,
                created_by: self.user_ids[0],
            })
            .execute(&mut conn)
            .await
            .expect("purchase debit");
    }

    async fn seed_capital_share(&self, member_id: Uuid, amount_cents: i64) {
        let mut conn = self.pool.get().await.expect("conn");
        diesel::insert_into(capital_shares::table)
            .values(&NewCapitalShare {
                member_id,
                amount_cents,
                payment_status: CapitalSharePaymentStatus::Paid,
                paid_at: Some(OffsetDateTime::now_utc()),
            })
            .execute(&mut conn)
            .await
            .expect("capital share");
    }

    async fn seed_surplus(&self, total_cents: i64, criterion: DistributionCriteria) -> Surplus {
        let mut conn = self.pool.get().await.expect("conn");
        let (period_start, period_end) = wide_period();
        diesel::insert_into(surpluses::table)
            .values(&NewSurplus {
                unit_id: self.unit_id,
                period_start,
                period_end,
                total_amount_cents: total_cents,
                distribution_criteria: criterion,
                status: SurplusStatus::Calculated,
                assembly_minutes_reference: None,
                approved_by: None,
                approved_at: None,
            })
            .returning(Surplus::as_returning())
            .get_result(&mut conn)
            .await
            .expect("surplus")
    }

    async fn seed_credit_ledger(&self, member_id: Uuid) {
        let mut conn = self.pool.get().await.expect("conn");
        diesel::insert_into(credit_ledgers::table)
            .values(&NewCreditLedger {
                member_id,
                credit_limit_cents: 100_000,
            })
            .execute(&mut conn)
            .await
            .expect("credit ledger");
    }

    // A surplus already approved by the assembly, ready to be distributed.
    async fn seed_approved_surplus(
        &self,
        total_cents: i64,
        criterion: DistributionCriteria,
    ) -> Surplus {
        let mut conn = self.pool.get().await.expect("conn");
        let (period_start, period_end) = wide_period();
        diesel::insert_into(surpluses::table)
            .values(&NewSurplus {
                unit_id: self.unit_id,
                period_start,
                period_end,
                total_amount_cents: total_cents,
                distribution_criteria: criterion,
                status: SurplusStatus::ApprovedByAssembly,
                assembly_minutes_reference: Some("Ata 2027-001".to_string()),
                approved_by: Some(self.user_ids[0]),
                approved_at: Some(OffsetDateTime::now_utc()),
            })
            .returning(Surplus::as_returning())
            .get_result(&mut conn)
            .await
            .expect("approved surplus")
    }

    async fn cleanup(self) {
        let mut conn = self.pool.get().await.expect("conn");
        let member_ids = vec![self.member_a, self.member_b, self.member_c];
        let _ = diesel::delete(
            financial_entries::table.filter(financial_entries::member_id.eq_any(&member_ids)),
        )
        .execute(&mut conn)
        .await;
        let _ = diesel::delete(
            capital_shares::table.filter(capital_shares::member_id.eq_any(&member_ids)),
        )
        .execute(&mut conn)
        .await;
        let _ = diesel::delete(
            credit_ledgers::table.filter(credit_ledgers::member_id.eq_any(&member_ids)),
        )
        .execute(&mut conn)
        .await;
        let _ = diesel::delete(
            surplus_distributions::table
                .filter(surplus_distributions::member_id.eq_any(&member_ids)),
        )
        .execute(&mut conn)
        .await;
        let _ = diesel::delete(surpluses::table.filter(surpluses::unit_id.eq(self.unit_id)))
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

fn share_for(shares: &[backend::services::surplus_service::MemberShare], member_id: Uuid) -> i64 {
    shares
        .iter()
        .find(|share| share.member_id == member_id)
        .map(|share| share.amount_cents)
        .unwrap_or(0)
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

static CATALOG_SEED_MUTEX: std::sync::Mutex<()> = std::sync::Mutex::new(());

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

// An admin subject: the canonical admin role carries the Surpluses authority.
async fn admin_subject(pool: &DBPool) -> Uuid {
    let mut conn = pool.get().await.expect("conn");
    let security = SecurityService::from_config(&test_config()).expect("security");
    let user_id = insert_user(&mut conn, &security).await;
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

async fn json_body(response: actix_web::dev::ServiceResponse) -> (StatusCode, Value) {
    let status = response.status();
    let bytes = actix_web::body::to_bytes(response.into_body())
        .await
        .expect("body");
    (status, serde_json::from_slice(&bytes).expect("json"))
}

macro_rules! admin_app {
    ($pool:expr) => {{
        let container = web::Data::new(AppContainer::new($pool, redis_pool(), test_config()));
        test::init_service(
            App::new().app_data(container).service(
                web::scope("/admin")
                    .wrap(JwtAuth::new(JwtAuthConfig::new(vec![])))
                    .configure(surpluses_controller::config),
            ),
        )
        .await
    }};
}

#[actix_web::test]
async fn distributes_by_transaction_volume_and_excludes_inactive_members() {
    let fixture = Fixture::new().await;
    // The suspended member moved the most, but only active members share.
    fixture.seed_purchase_debit(fixture.member_a, 30_000).await;
    fixture.seed_purchase_debit(fixture.member_b, 50_000).await;
    fixture.seed_purchase_debit(fixture.member_c, 10_000).await;
    let surplus = fixture
        .seed_surplus(10_000, DistributionCriteria::TransactionVolume)
        .await;

    let service = SurplusService::new(fixture.pool.clone());
    let shares = service
        .calculate_distribution(&surplus)
        .await
        .expect("distribution");

    assert_eq!(share_for(&shares, fixture.member_a), 7_500);
    assert_eq!(share_for(&shares, fixture.member_c), 2_500);
    assert_eq!(
        shares
            .iter()
            .filter(|s| s.member_id == fixture.member_b)
            .count(),
        0,
        "the suspended member must not share"
    );
    assert_eq!(shares.iter().map(|s| s.amount_cents).sum::<i64>(), 10_000);

    fixture.cleanup().await;
}

#[actix_web::test]
async fn approves_a_calculated_surplus_with_the_assembly_minutes() {
    let fixture = Fixture::new().await;
    let surplus = fixture
        .seed_surplus(10_000, DistributionCriteria::TransactionVolume)
        .await;
    let service = SurplusService::new(fixture.pool.clone());
    let approver = fixture.user_ids[0];

    // A blank minutes reference is refused: distribution needs registered minutes.
    let blank = service
        .approve_by_assembly(surplus.id, approver, "   ")
        .await;
    assert!(
        blank.is_err(),
        "a blank assembly minutes reference must be refused"
    );

    // An oversized reference is refused: a minutes citation is short text.
    let too_long = service
        .approve_by_assembly(surplus.id, approver, &"x".repeat(501))
        .await;
    assert!(
        too_long.is_err(),
        "an oversized assembly minutes reference must be refused"
    );

    // The approval stamps the reviewer, the time and the reference.
    let approved = service
        .approve_by_assembly(surplus.id, approver, "Ata 2027-001")
        .await
        .expect("approve with minutes");
    assert_eq!(approved.status, SurplusStatus::ApprovedByAssembly);
    assert_eq!(approved.approved_by, Some(approver));
    assert!(approved.approved_at.is_some());
    assert_eq!(
        approved.assembly_minutes_reference.as_deref(),
        Some("Ata 2027-001")
    );

    // A second approval is refused: only a calculated surplus can be approved.
    let again = service
        .approve_by_assembly(surplus.id, approver, "Ata 2027-002")
        .await;
    assert!(
        again.is_err(),
        "an already approved surplus cannot be approved again"
    );

    fixture.cleanup().await;
}

#[actix_web::test]
async fn distributes_an_approved_surplus_to_member_credit() {
    let fixture = Fixture::new().await;
    fixture.seed_credit_ledger(fixture.member_a).await;
    fixture.seed_credit_ledger(fixture.member_c).await;
    fixture.seed_capital_share(fixture.member_a, 30_000).await;
    fixture.seed_capital_share(fixture.member_c, 10_000).await;
    let surplus = fixture
        .seed_approved_surplus(10_000, DistributionCriteria::CapitalShare)
        .await;

    let service = SurplusService::new(fixture.pool.clone());
    let distributed = service
        .distribute(surplus.id, fixture.user_ids[0])
        .await
        .expect("distribute");
    assert_eq!(distributed.status, SurplusStatus::Distributed);

    // The share lands in each active member's credit ledger.
    let mut conn = fixture.pool.get().await.expect("conn");
    let balance_a: i64 = credit_ledgers::table
        .filter(credit_ledgers::member_id.eq(fixture.member_a))
        .select(credit_ledgers::balance_cents)
        .first(&mut conn)
        .await
        .expect("ledger a");
    let balance_c: i64 = credit_ledgers::table
        .filter(credit_ledgers::member_id.eq(fixture.member_c))
        .select(credit_ledgers::balance_cents)
        .first(&mut conn)
        .await
        .expect("ledger c");
    assert_eq!(balance_a, 7_500);
    assert_eq!(balance_c, 2_500);

    // The suspended member received nothing.
    let b_rows: i64 = surplus_distributions::table
        .filter(surplus_distributions::surplus_id.eq(surplus.id))
        .filter(surplus_distributions::member_id.eq(fixture.member_b))
        .count()
        .get_result(&mut conn)
        .await
        .expect("count b");
    assert_eq!(b_rows, 0);

    // The credit entries carry the surplus link for traceability.
    let linked_entries: i64 = financial_entries::table
        .filter(financial_entries::surplus_id.eq(surplus.id))
        .count()
        .get_result(&mut conn)
        .await
        .expect("count linked entries");
    assert_eq!(linked_entries, 2);

    fixture.cleanup().await;
}

#[actix_web::test]
async fn distributes_skipping_active_members_with_a_zero_weight() {
    let fixture = Fixture::new().await;
    fixture.seed_credit_ledger(fixture.member_a).await;
    fixture.seed_credit_ledger(fixture.member_c).await;
    // Only member_a bought in the period: member_c is Active but carries no
    // TransactionVolume weight, so its share floors to zero.
    fixture.seed_purchase_debit(fixture.member_a, 50_000).await;
    let surplus = fixture
        .seed_approved_surplus(10_000, DistributionCriteria::TransactionVolume)
        .await;

    let service = SurplusService::new(fixture.pool.clone());
    // A zero-cent credit would violate the financial_entries positive-amount
    // constraint, so the zero share must be skipped instead of posted.
    let distributed = service
        .distribute(surplus.id, fixture.user_ids[0])
        .await
        .expect("distribute with a zero-weight active member");
    assert_eq!(distributed.status, SurplusStatus::Distributed);

    let mut conn = fixture.pool.get().await.expect("conn");
    let balance_a: i64 = credit_ledgers::table
        .filter(credit_ledgers::member_id.eq(fixture.member_a))
        .select(credit_ledgers::balance_cents)
        .first(&mut conn)
        .await
        .expect("ledger a");
    assert_eq!(balance_a, 10_000);

    // The zero-weight member got neither a distribution row nor a credit entry.
    let c_distributions: i64 = surplus_distributions::table
        .filter(surplus_distributions::surplus_id.eq(surplus.id))
        .filter(surplus_distributions::member_id.eq(fixture.member_c))
        .count()
        .get_result(&mut conn)
        .await
        .expect("count c distributions");
    assert_eq!(c_distributions, 0);
    let c_credits: i64 = financial_entries::table
        .filter(financial_entries::member_id.eq(fixture.member_c))
        .filter(financial_entries::entry_type.eq(FinancialEntryType::SurplusCredit))
        .count()
        .get_result(&mut conn)
        .await
        .expect("count c credits");
    assert_eq!(c_credits, 0);

    fixture.cleanup().await;
}

#[actix_web::test]
async fn refuses_to_distribute_a_surplus_that_is_not_approved() {
    let fixture = Fixture::new().await;
    let surplus = fixture
        .seed_surplus(10_000, DistributionCriteria::CapitalShare)
        .await;

    let service = SurplusService::new(fixture.pool.clone());
    let result = service.distribute(surplus.id, fixture.user_ids[0]).await;
    assert!(
        result.is_err(),
        "a calculated surplus cannot be distributed"
    );

    fixture.cleanup().await;
}

#[actix_web::test]
async fn refuses_a_second_distribution_of_the_same_surplus() {
    let fixture = Fixture::new().await;
    fixture.seed_credit_ledger(fixture.member_a).await;
    fixture.seed_credit_ledger(fixture.member_c).await;
    fixture.seed_capital_share(fixture.member_a, 10_000).await;
    let surplus = fixture
        .seed_approved_surplus(10_000, DistributionCriteria::CapitalShare)
        .await;

    let service = SurplusService::new(fixture.pool.clone());
    service
        .distribute(surplus.id, fixture.user_ids[0])
        .await
        .expect("first distribution");
    let second = service.distribute(surplus.id, fixture.user_ids[0]).await;
    assert!(
        second.is_err(),
        "a distributed surplus cannot be distributed twice"
    );

    fixture.cleanup().await;
}

#[actix_web::test]
async fn admin_approves_and_distributes_a_surplus_over_http() {
    seed_catalog();
    let fixture = Fixture::new().await;
    fixture.seed_credit_ledger(fixture.member_a).await;
    fixture.seed_credit_ledger(fixture.member_c).await;
    fixture.seed_capital_share(fixture.member_a, 30_000).await;
    fixture.seed_capital_share(fixture.member_c, 10_000).await;
    let surplus = fixture
        .seed_surplus(10_000, DistributionCriteria::CapitalShare)
        .await;

    let admin = admin_subject(&fixture.pool).await;
    let token = token_for(admin);
    let app = admin_app!(fixture.pool.clone());

    // The assembly approves the calculated surplus with registered minutes.
    let approve = test::TestRequest::post()
        .uri(&format!("/admin/surpluses/{}/approve", surplus.id))
        .insert_header(("authorization", format!("Bearer {token}")))
        .set_json(json!({ "assembly_minutes_reference": "Ata 2027-001" }))
        .to_request();
    let (status, body) = json_body(test::call_service(&app, approve).await).await;
    assert_eq!(status, StatusCode::OK, "approve body: {body}");
    assert_eq!(body["status"], "ApprovedByAssembly");

    // The approved surplus is then distributed to member credit.
    let distribute = test::TestRequest::post()
        .uri(&format!("/admin/surpluses/{}/distribute", surplus.id))
        .insert_header(("authorization", format!("Bearer {token}")))
        .to_request();
    let (status, body) = json_body(test::call_service(&app, distribute).await).await;
    assert_eq!(status, StatusCode::OK, "distribute body: {body}");
    assert_eq!(body["status"], "Distributed");

    fixture.cleanup().await;
}

#[actix_web::test]
async fn distributes_by_capital_share() {
    let fixture = Fixture::new().await;
    fixture.seed_capital_share(fixture.member_a, 30_000).await;
    fixture.seed_capital_share(fixture.member_c, 10_000).await;
    let surplus = fixture
        .seed_surplus(10_000, DistributionCriteria::CapitalShare)
        .await;

    let service = SurplusService::new(fixture.pool.clone());
    let shares = service
        .calculate_distribution(&surplus)
        .await
        .expect("distribution");

    assert_eq!(share_for(&shares, fixture.member_a), 7_500);
    assert_eq!(share_for(&shares, fixture.member_c), 2_500);
    assert_eq!(shares.iter().map(|s| s.amount_cents).sum::<i64>(), 10_000);

    fixture.cleanup().await;
}
