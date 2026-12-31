//! Integration tests for the mutual credit domain service.
//!
//! The service owns the one financial invariant the database cannot express
//! across two tables: a financial entry and the resulting ledger balance are
//! committed together, and a posting that crosses the member's limit aborts
//! the whole transaction. These tests run against the real test database.
//!
//! Prerequisites: Postgres at DATABASE_URL_TEST with migrations applied.

use deadpool::managed::Pool;
use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use diesel_async::pooled_connection::AsyncDieselConnectionManager;
use uuid::Uuid;

use backend::config::test_config::test_config;
use backend::models::credit_ledger::{CreditLedger, NewCreditLedger};
use backend::models::member::{MemberStatus, NewMember};
use backend::models::unit::{NewUnit, UnitStatus};
use backend::security::SecurityService;
use backend::services::mutual_credit_service::MutualCreditService;

type DbPool = Pool<AsyncDieselConnectionManager<diesel_async::AsyncPgConnection>>;

fn database_url() -> String {
    std::env::var("DATABASE_URL_TEST")
        .unwrap_or_else(|_| "postgres://postgres:gil123@localhost:5432/test_db".to_string())
}

struct CreditFixture {
    pool: DbPool,
    user_id: Uuid,
    unit_id: Uuid,
    member_id: Uuid,
}

impl CreditFixture {
    async fn new(limit_cents: i64) -> (Self, CreditLedger) {
        let manager =
            AsyncDieselConnectionManager::<diesel_async::AsyncPgConnection>::new(database_url());
        let pool: DbPool = Pool::builder(manager).max_size(4).build().expect("pool");

        let config = test_config();
        let security = SecurityService::from_config(&config).expect("security service");
        let email = format!("credit-{}@example.com", Uuid::new_v4());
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
            .expect("insert user");

        let unit = diesel::insert_into(backend::db::schema::units::table)
            .values(&NewUnit {
                name: format!("Credit Unit {}", Uuid::new_v4()),
                city: "Fortaleza".to_string(),
                state: "CE".to_string(),
                status: UnitStatus::Active,
            })
            .returning(backend::models::unit::Unit::as_returning())
            .get_result(&mut *conn)
            .await
            .expect("insert unit");

        let member = diesel::insert_into(backend::db::schema::members::table)
            .values(&NewMember {
                user_id,
                unit_id: unit.id,
                membership_number: format!("C-{}", Uuid::new_v4()),
                status: MemberStatus::Active,
                joined_at: Some(
                    time::Date::from_calendar_date(2026, time::Month::December, 31)
                        .expect("valid date"),
                ),
            })
            .returning(backend::models::member::Member::as_returning())
            .get_result(&mut *conn)
            .await
            .expect("insert member");

        let ledger = diesel::insert_into(backend::db::schema::credit_ledgers::table)
            .values(&NewCreditLedger {
                member_id: member.id,
                credit_limit_cents: limit_cents,
            })
            .returning(CreditLedger::as_returning())
            .get_result(&mut *conn)
            .await
            .expect("insert ledger");

        (
            Self {
                pool,
                user_id,
                unit_id: unit.id,
                member_id: member.id,
            },
            ledger,
        )
    }

    fn service(&self) -> MutualCreditService {
        MutualCreditService::new(self.pool.clone())
    }

    async fn ledger_balance(&self) -> i64 {
        let mut conn = self.pool.get().await.expect("connection");
        backend::db::schema::credit_ledgers::table
            .filter(backend::db::schema::credit_ledgers::member_id.eq(self.member_id))
            .select(backend::db::schema::credit_ledgers::balance_cents)
            .first(&mut *conn)
            .await
            .expect("balance")
    }

    async fn entry_count(&self) -> i64 {
        let mut conn = self.pool.get().await.expect("connection");
        backend::db::schema::financial_entries::table
            .filter(backend::db::schema::financial_entries::member_id.eq(self.member_id))
            .count()
            .get_result(&mut *conn)
            .await
            .expect("count")
    }

    async fn cleanup(self) {
        let mut conn = self.pool.get().await.expect("connection");
        use backend::db::schema::{credit_ledgers, financial_entries, members, units, users};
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
        let _ = diesel::delete(units::table.find(self.unit_id))
            .execute(&mut *conn)
            .await;
        let _ = diesel::delete(users::table.find(self.user_id))
            .execute(&mut *conn)
            .await;
    }
}

#[actix_web::test]
async fn purchase_debit_updates_balance_and_allows_the_exact_limit() {
    let (fixture, _ledger) = CreditFixture::new(5000).await;
    let service = fixture.service();

    let first = service
        .debit_purchase(fixture.member_id, 2000, None, fixture.user_id, None)
        .await
        .expect("first debit");
    assert_eq!(first.ledger.balance_cents, -2000);
    assert_eq!(first.entry.amount_cents, 2000);

    let second = service
        .debit_purchase(fixture.member_id, 3000, None, fixture.user_id, None)
        .await
        .expect("debit reaching the exact limit is allowed");
    assert_eq!(second.ledger.balance_cents, -5000);
    assert_eq!(fixture.ledger_balance().await, -5000);
    assert_eq!(fixture.entry_count().await, 2);

    fixture.cleanup().await;
}

#[actix_web::test]
async fn debit_beyond_the_limit_rolls_back_entry_and_balance() {
    let (fixture, _ledger) = CreditFixture::new(5000).await;
    let service = fixture.service();

    service
        .debit_purchase(fixture.member_id, 5000, None, fixture.user_id, None)
        .await
        .expect("debit up to the limit");

    let rejected = service
        .debit_purchase(fixture.member_id, 1, None, fixture.user_id, None)
        .await;
    assert!(rejected.is_err(), "a debit past the limit must be rejected");

    assert_eq!(fixture.ledger_balance().await, -5000);
    assert_eq!(
        fixture.entry_count().await,
        1,
        "the rejected posting must not leave a financial entry"
    );

    fixture.cleanup().await;
}

#[actix_web::test]
async fn payment_credit_reduces_the_debt() {
    let (fixture, _ledger) = CreditFixture::new(5000).await;
    let service = fixture.service();

    service
        .debit_purchase(fixture.member_id, 3000, None, fixture.user_id, None)
        .await
        .expect("debit");
    let payment = service
        .credit_payment(fixture.member_id, 1000, None, fixture.user_id, None)
        .await
        .expect("payment credit");

    assert_eq!(payment.ledger.balance_cents, -2000);
    assert_eq!(payment.entry.amount_cents, 1000);
    assert_eq!(fixture.ledger_balance().await, -2000);

    fixture.cleanup().await;
}

#[actix_web::test]
async fn reversal_restores_balance_and_the_original_cannot_be_reversed_twice() {
    let (fixture, _ledger) = CreditFixture::new(5000).await;
    let service = fixture.service();

    let debit = service
        .debit_purchase(fixture.member_id, 2000, None, fixture.user_id, None)
        .await
        .expect("debit");
    assert_eq!(debit.ledger.balance_cents, -2000);

    let reversal = service
        .reverse_entry(
            debit.entry.id,
            fixture.user_id,
            Some("cancelamento".to_string()),
        )
        .await
        .expect("reversal");
    assert_eq!(reversal.ledger.balance_cents, 0);
    assert_eq!(
        reversal.entry.reverses_entry_id,
        Some(debit.entry.id),
        "the reversal references the original entry"
    );

    let second_reversal = service
        .reverse_entry(debit.entry.id, fixture.user_id, None)
        .await;
    assert!(second_reversal.is_err(), "reversing twice must fail");

    let reversal_of_reversal = service
        .reverse_entry(reversal.entry.id, fixture.user_id, None)
        .await;
    assert!(
        reversal_of_reversal.is_err(),
        "a reversal cannot itself be reversed through this path"
    );

    assert_eq!(fixture.ledger_balance().await, 0);
    assert_eq!(fixture.entry_count().await, 2);

    fixture.cleanup().await;
}

#[actix_web::test]
async fn reconciliation_matches_after_mixed_postings_and_detects_drift() {
    let (fixture, _ledger) = CreditFixture::new(10_000).await;
    let service = fixture.service();

    let debit = service
        .debit_purchase(fixture.member_id, 2000, None, fixture.user_id, None)
        .await
        .expect("debit");
    service
        .credit_payment(fixture.member_id, 500, None, fixture.user_id, None)
        .await
        .expect("payment");
    service
        .reverse_entry(debit.entry.id, fixture.user_id, None)
        .await
        .expect("reversal");

    // -2000 + 500 + 2000 = +500
    let report = service
        .reconcile(fixture.member_id)
        .await
        .expect("reconcile");
    assert_eq!(report.entry_count, 3);
    assert_eq!(report.computed_balance_cents, 500);
    assert_eq!(report.ledger_balance_cents, 500);
    assert!(report.matches);

    // Simulate drift: the stored balance no longer equals the entry sum. The
    // value stays inside the limit so the database CHECK does not mask it.
    let mut conn = fixture.pool.get().await.expect("connection");
    diesel::update(
        backend::db::schema::credit_ledgers::table
            .filter(backend::db::schema::credit_ledgers::member_id.eq(fixture.member_id)),
    )
    .set(backend::db::schema::credit_ledgers::balance_cents.eq(9999))
    .execute(&mut *conn)
    .await
    .expect("corrupt balance");

    let drifted = service
        .reconcile(fixture.member_id)
        .await
        .expect("reconcile");
    assert!(!drifted.matches);
    assert_eq!(drifted.ledger_balance_cents, 9999);
    assert_eq!(drifted.computed_balance_cents, 500);

    fixture.cleanup().await;
}
