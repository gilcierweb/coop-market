//! Integration tests for order placement and its stock/credit side effects.
//!
//! The order service is the transaction boundary that keeps the order
//! aggregate, stock reservations and mutual credit debit consistent: any
//! failure rolls the whole placement back.

use deadpool::managed::Pool;
use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use diesel_async::pooled_connection::AsyncDieselConnectionManager;
use uuid::Uuid;

use backend::config::test_config::test_config;
use backend::models::category::NewCategory;
use backend::models::credit_ledger::NewCreditLedger;
use backend::models::member::{MemberStatus, NewMember};
use backend::models::order::{OrderPaymentMethod, OrderStatus};
use backend::models::payment::{PaymentMethod, PaymentStatus};
use backend::models::product::{NewProduct, Product, ProductStatus, UnitOfMeasure};
use backend::models::unit::{NewUnit, UnitStatus};
use backend::security::SecurityService;
use backend::services::order_service::{OrderService, PlaceOrderItem};

type DbPool = Pool<AsyncDieselConnectionManager<diesel_async::AsyncPgConnection>>;

fn database_url() -> String {
    std::env::var("DATABASE_URL_TEST")
        .unwrap_or_else(|_| "postgres://postgres:gil123@localhost:5432/test_db".to_string())
}

struct OrderFixture {
    pool: DbPool,
    user_id: Uuid,
    unit_id: Uuid,
    category_id: Uuid,
    member_id: Uuid,
    product_ids: Vec<Uuid>,
}

impl OrderFixture {
    async fn new(credit_limit_cents: i64) -> Self {
        let manager =
            AsyncDieselConnectionManager::<diesel_async::AsyncPgConnection>::new(database_url());
        let pool: DbPool = Pool::builder(manager).max_size(4).build().expect("pool");

        let config = test_config();
        let security = SecurityService::from_config(&config).expect("security");
        let email = format!("order-{}@example.com", Uuid::new_v4());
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
            .expect("user");

        let unit = diesel::insert_into(backend::db::schema::units::table)
            .values(&NewUnit {
                name: format!("Order Unit {}", Uuid::new_v4()),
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
                slug: format!("order-cat-{}", Uuid::new_v4()),
                name: "Order Category".to_string(),
            })
            .returning(backend::models::category::Category::as_returning())
            .get_result(&mut *conn)
            .await
            .expect("category");

        let member = diesel::insert_into(backend::db::schema::members::table)
            .values(&NewMember {
                user_id,
                unit_id: unit.id,
                membership_number: format!("O-{}", Uuid::new_v4()),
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
                credit_limit_cents,
            })
            .execute(&mut *conn)
            .await
            .expect("ledger");

        Self {
            pool,
            user_id,
            unit_id: unit.id,
            category_id: category.id,
            member_id: member.id,
            product_ids: Vec::new(),
        }
    }

    async fn create_product(
        &mut self,
        market_price_cents: i64,
        discount_percent: i16,
        stock_quantity: i32,
    ) -> Product {
        let mut conn = self.pool.get().await.expect("connection");
        let product = diesel::insert_into(backend::db::schema::products::table)
            .values(&NewProduct {
                unit_id: self.unit_id,
                category_id: self.category_id,
                supplier_id: None,
                name: format!("Produto Pedido {}", Uuid::new_v4()),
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
                status: ProductStatus::Active,
            })
            .returning(Product::as_returning())
            .get_result(&mut *conn)
            .await
            .expect("product");
        self.product_ids.push(product.id);
        product
    }

    fn service(&self) -> OrderService {
        OrderService::new(
            self.pool.clone(),
            backend::services::pix_brcode::PixSettings::from_config(&test_config()),
        )
    }

    async fn order_count(&self) -> i64 {
        let mut conn = self.pool.get().await.expect("connection");
        backend::db::schema::orders::table
            .filter(backend::db::schema::orders::member_id.eq(self.member_id))
            .count()
            .get_result(&mut *conn)
            .await
            .expect("order count")
    }

    async fn stock_of(&self, product_id: Uuid) -> i32 {
        let mut conn = self.pool.get().await.expect("connection");
        backend::db::schema::products::table
            .find(product_id)
            .select(backend::db::schema::products::stock_quantity)
            .first(&mut *conn)
            .await
            .expect("stock")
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

    async fn financial_entry_count(&self) -> i64 {
        let mut conn = self.pool.get().await.expect("connection");
        backend::db::schema::financial_entries::table
            .filter(backend::db::schema::financial_entries::member_id.eq(self.member_id))
            .count()
            .get_result(&mut *conn)
            .await
            .expect("entry count")
    }

    async fn order_status(&self, order_id: Uuid) -> OrderStatus {
        let mut conn = self.pool.get().await.expect("connection");
        backend::db::schema::orders::table
            .find(order_id)
            .select(backend::db::schema::orders::status)
            .first(&mut *conn)
            .await
            .expect("order status")
    }

    async fn payment_status_for_order(&self, order_id: Uuid) -> PaymentStatus {
        let mut conn = self.pool.get().await.expect("connection");
        backend::db::schema::payments::table
            .filter(backend::db::schema::payments::order_id.eq(order_id))
            .select(backend::db::schema::payments::status)
            .first(&mut *conn)
            .await
            .expect("payment status")
    }

    /// Moves an order's creation timestamp into the past so the TTL selection
    /// treats it as expired without waiting in real time.
    async fn backdate_order_hours(&self, order_id: Uuid, hours: i64) {
        let mut conn = self.pool.get().await.expect("connection");
        diesel::sql_query(
            "UPDATE orders SET created_at = NOW() - ($2 * INTERVAL '1 hour') WHERE id = $1",
        )
        .bind::<diesel::sql_types::Uuid, _>(order_id)
        .bind::<diesel::sql_types::Int8, _>(hours)
        .execute(&mut *conn)
        .await
        .expect("backdate order");
    }

    async fn cleanup(self) {
        let mut conn = self.pool.get().await.expect("connection");
        use backend::db::schema::{
            categories, credit_ledgers, financial_entries, members, orders, products,
            stock_movements, units, users,
        };
        let _ = diesel::delete(
            stock_movements::table
                .filter(stock_movements::product_id.eq_any(self.product_ids.clone())),
        )
        .execute(&mut *conn)
        .await;
        let _ = diesel::delete(
            financial_entries::table.filter(financial_entries::member_id.eq(self.member_id)),
        )
        .execute(&mut *conn)
        .await;
        // Payments reference orders without ON DELETE CASCADE, so remove them
        // first or the order deletion hits the payment foreign key.
        let _ = diesel::delete(
            backend::db::schema::payments::table
                .filter(backend::db::schema::payments::member_id.eq(self.member_id)),
        )
        .execute(&mut *conn)
        .await;
        // order_items cascade from orders.
        let _ = diesel::delete(orders::table.filter(orders::member_id.eq(self.member_id)))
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
        let _ =
            diesel::delete(products::table.filter(products::id.eq_any(self.product_ids.clone())))
                .execute(&mut *conn)
                .await;
        let _ = diesel::delete(categories::table.find(self.category_id))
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
async fn place_order_copies_unit_snapshots_price_and_recalculates_total() {
    let mut fixture = OrderFixture::new(100_000).await;
    // market 1000, 20% off -> cooperative price 800
    let rice = fixture.create_product(1000, 20, 10).await;
    // market 2000, 50% off -> cooperative price 1000
    let beans = fixture.create_product(2000, 50, 10).await;

    let placement = fixture
        .service()
        .place_order(
            fixture.member_id,
            OrderPaymentMethod::Upfront,
            vec![
                PlaceOrderItem {
                    product_id: rice.id,
                    quantity: 2,
                },
                PlaceOrderItem {
                    product_id: beans.id,
                    quantity: 1,
                },
            ],
            fixture.user_id,
        )
        .await
        .expect("order placed");

    assert_eq!(placement.order.unit_id, fixture.unit_id);
    assert_eq!(placement.order.member_id, fixture.member_id);
    assert_eq!(placement.order.total_amount_cents, 2 * 800 + 1000);
    assert_eq!(placement.items.len(), 2);

    let rice_item = placement
        .items
        .iter()
        .find(|item| item.product_id == rice.id)
        .expect("rice item");
    assert_eq!(rice_item.unit_price_cents, 800);
    assert_eq!(rice_item.quantity, 2);

    assert_eq!(fixture.stock_of(rice.id).await, 8);
    assert_eq!(fixture.stock_of(beans.id).await, 9);
    // Upfront orders do not post mutual credit.
    assert_eq!(fixture.ledger_balance().await, 0);
    assert_eq!(fixture.financial_entry_count().await, 0);

    fixture.cleanup().await;
}

#[actix_web::test]
async fn insufficient_stock_fails_and_rolls_the_order_back() {
    let mut fixture = OrderFixture::new(100_000).await;
    let scarce = fixture.create_product(1000, 20, 1).await;

    let result = fixture
        .service()
        .place_order(
            fixture.member_id,
            OrderPaymentMethod::Upfront,
            vec![PlaceOrderItem {
                product_id: scarce.id,
                quantity: 2,
            }],
            fixture.user_id,
        )
        .await;

    assert!(result.is_err(), "ordering more than stock must fail");
    assert_eq!(fixture.order_count().await, 0);
    assert_eq!(fixture.stock_of(scarce.id).await, 1);

    fixture.cleanup().await;
}

#[actix_web::test]
async fn credit_over_limit_fails_and_rolls_back_stock_and_order() {
    let mut fixture = OrderFixture::new(100).await;
    // market 10000, 15% off -> 8500, above the 100-cent limit; stock is ample
    let expensive = fixture.create_product(10000, 15, 5).await;

    let result = fixture
        .service()
        .place_order(
            fixture.member_id,
            OrderPaymentMethod::MutualCredit,
            vec![PlaceOrderItem {
                product_id: expensive.id,
                quantity: 1,
            }],
            fixture.user_id,
        )
        .await;

    assert!(
        result.is_err(),
        "credit beyond the limit must reject the order"
    );
    assert_eq!(fixture.order_count().await, 0);
    assert_eq!(
        fixture.stock_of(expensive.id).await,
        5,
        "stock reservation rolls back"
    );
    assert_eq!(fixture.ledger_balance().await, 0);
    assert_eq!(fixture.financial_entry_count().await, 0);

    fixture.cleanup().await;
}

#[actix_web::test]
async fn mutual_credit_order_within_limit_debits_the_ledger() {
    let mut fixture = OrderFixture::new(100_000).await;
    let product = fixture.create_product(1000, 20, 5).await;

    let placement = fixture
        .service()
        .place_order(
            fixture.member_id,
            OrderPaymentMethod::MutualCredit,
            vec![PlaceOrderItem {
                product_id: product.id,
                quantity: 1,
            }],
            fixture.user_id,
        )
        .await
        .expect("credit order within limit");

    assert_eq!(placement.order.total_amount_cents, 800);
    assert_eq!(fixture.ledger_balance().await, -800);
    assert_eq!(fixture.financial_entry_count().await, 1);

    fixture.cleanup().await;
}

#[actix_web::test]
async fn cancel_returns_stock_reverses_credit_and_cannot_cancel_twice() {
    let mut fixture = OrderFixture::new(100_000).await;
    let product = fixture.create_product(1000, 20, 5).await;

    let placement = fixture
        .service()
        .place_order(
            fixture.member_id,
            OrderPaymentMethod::MutualCredit,
            vec![PlaceOrderItem {
                product_id: product.id,
                quantity: 2,
            }],
            fixture.user_id,
        )
        .await
        .expect("order placed");

    assert_eq!(fixture.stock_of(product.id).await, 3);
    assert_eq!(fixture.ledger_balance().await, -1600);

    let cancelled = fixture
        .service()
        .cancel_order(placement.order.id, fixture.user_id)
        .await
        .expect("cancel");
    assert_eq!(cancelled.status, OrderStatus::Cancelled);
    assert_eq!(fixture.stock_of(product.id).await, 5, "stock is returned");
    assert_eq!(
        fixture.ledger_balance().await,
        0,
        "credit debit is reversed"
    );
    assert_eq!(
        fixture.financial_entry_count().await,
        2,
        "debit plus reversal are stored"
    );

    let second_cancel = fixture
        .service()
        .cancel_order(placement.order.id, fixture.user_id)
        .await;
    assert!(
        second_cancel.is_err(),
        "a cancelled order cannot cancel again"
    );

    fixture.cleanup().await;
}

#[actix_web::test]
async fn picked_up_order_advances_state_and_rejects_double_pickup() {
    let mut fixture = OrderFixture::new(100_000).await;
    let product = fixture.create_product(1000, 20, 5).await;

    let placement = fixture
        .service()
        .place_order(
            fixture.member_id,
            OrderPaymentMethod::Upfront,
            vec![PlaceOrderItem {
                product_id: product.id,
                quantity: 1,
            }],
            fixture.user_id,
        )
        .await
        .expect("order placed");

    let picked_up = fixture
        .service()
        .mark_picked_up(placement.order.id)
        .await
        .expect("pickup");
    assert_eq!(picked_up.status, OrderStatus::PickedUp);

    let again = fixture.service().mark_picked_up(placement.order.id).await;
    assert!(again.is_err(), "a picked-up order cannot transition again");

    fixture.cleanup().await;
}

#[actix_web::test]
async fn empty_order_is_rejected() {
    let fixture = OrderFixture::new(100_000).await;
    let result = fixture
        .service()
        .place_order(
            fixture.member_id,
            OrderPaymentMethod::Upfront,
            Vec::new(),
            fixture.user_id,
        )
        .await;
    assert!(result.is_err());
    assert_eq!(fixture.order_count().await, 0);
    fixture.cleanup().await;
}

#[actix_web::test]
async fn tampered_cart_with_extreme_quantity_persists_nothing() {
    // The browser cart is untrusted: an attacker can rewrite the persisted
    // quantity to i32::MAX before checkout. Placement must reject it through
    // the stock guard and roll the order, items, movement and totals back.
    let mut fixture = OrderFixture::new(100_000).await;
    let product = fixture.create_product(1000, 20, 10).await;

    let result = fixture
        .service()
        .place_order(
            fixture.member_id,
            OrderPaymentMethod::Upfront,
            vec![PlaceOrderItem {
                product_id: product.id,
                quantity: i32::MAX,
            }],
            fixture.user_id,
        )
        .await;

    assert!(result.is_err(), "an extreme quantity must be rejected");
    assert_eq!(fixture.order_count().await, 0, "no order survives rollback");
    assert_eq!(
        fixture.stock_of(product.id).await,
        10,
        "reserved stock is restored by rollback"
    );
    assert_eq!(
        fixture.ledger_balance().await,
        0,
        "upfront placement never touches credit"
    );
    assert_eq!(fixture.financial_entry_count().await, 0);

    fixture.cleanup().await;
}

#[actix_web::test]
async fn every_order_gets_a_unique_persisted_pickup_code() {
    let mut fixture = OrderFixture::new(100_000).await;
    let product = fixture.create_product(1000, 20, 10).await;

    let first = fixture
        .service()
        .place_order(
            fixture.member_id,
            OrderPaymentMethod::Upfront,
            vec![PlaceOrderItem {
                product_id: product.id,
                quantity: 1,
            }],
            fixture.user_id,
        )
        .await
        .expect("first order");
    let second = fixture
        .service()
        .place_order(
            fixture.member_id,
            OrderPaymentMethod::Upfront,
            vec![PlaceOrderItem {
                product_id: product.id,
                quantity: 1,
            }],
            fixture.user_id,
        )
        .await
        .expect("second order");

    for placement in [&first, &second] {
        let code = &placement.order.pickup_code;
        assert_eq!(
            code.len(),
            8,
            "pickup code is eight Crockford chars: {code}"
        );
        assert!(
            code.chars()
                .all(|character| { "0123456789ABCDEFGHJKMNPQRSTVWXYZ".contains(character) }),
            "code uses the Crockford alphabet: {code}"
        );
    }
    assert_ne!(first.order.pickup_code, second.order.pickup_code);

    let mut conn = fixture.pool.get().await.expect("connection");
    let stored: String = backend::db::schema::orders::table
        .find(first.order.id)
        .select(backend::db::schema::orders::pickup_code)
        .first(&mut *conn)
        .await
        .expect("stored pickup code");
    assert_eq!(stored, first.order.pickup_code);

    fixture.cleanup().await;
}

#[actix_web::test]
async fn pix_order_creates_pending_payment_and_br_code() {
    let mut fixture = OrderFixture::new(100_000).await;
    // market 1000 with 20% discount -> cooperative price 800.
    let product = fixture.create_product(1000, 20, 10).await;

    let placement = fixture
        .service()
        .place_order(
            fixture.member_id,
            OrderPaymentMethod::Pix,
            vec![PlaceOrderItem {
                product_id: product.id,
                quantity: 1,
            }],
            fixture.user_id,
        )
        .await
        .expect("pix order");

    let pix = placement.pix.expect("pix charge info");
    assert_eq!(pix.txid, placement.order.pickup_code);
    assert_eq!(pix.amount_cents, 800);
    assert!(
        pix.br_code.starts_with("000201"),
        "br code: {}",
        pix.br_code
    );
    assert!(
        pix.br_code.contains("54048.00"),
        "amount field missing in {}",
        pix.br_code
    );
    assert!(
        pix.br_code
            .contains(&format!("0508{}", placement.order.pickup_code)),
        "txid field missing in {}",
        pix.br_code
    );

    let mut conn = fixture.pool.get().await.expect("connection");
    let payment = backend::db::schema::payments::table
        .filter(backend::db::schema::payments::order_id.eq(placement.order.id))
        .first::<backend::models::payment::Payment>(&mut *conn)
        .await
        .expect("payment row");
    assert_eq!(payment.method, PaymentMethod::Pix);
    assert_eq!(payment.status, PaymentStatus::Pending);
    assert_eq!(payment.amount_cents, 800);
    assert_eq!(
        payment.gateway_reference.as_deref(),
        Some(placement.order.pickup_code.as_str())
    );

    fixture.cleanup().await;
}

#[actix_web::test]
async fn confirm_pix_payment_advances_order_and_is_idempotent() {
    let mut fixture = OrderFixture::new(100_000).await;
    let product = fixture.create_product(1000, 20, 10).await;
    let placement = fixture
        .service()
        .place_order(
            fixture.member_id,
            OrderPaymentMethod::Pix,
            vec![PlaceOrderItem {
                product_id: product.id,
                quantity: 1,
            }],
            fixture.user_id,
        )
        .await
        .expect("pix order");

    let confirmed = fixture
        .service()
        .confirm_pix_payment(placement.order.id)
        .await
        .expect("confirmation");
    assert_eq!(confirmed.status, OrderStatus::Confirmed);
    assert_eq!(
        fixture.payment_status_for_order(placement.order.id).await,
        PaymentStatus::Confirmed
    );

    let again = fixture
        .service()
        .confirm_pix_payment(placement.order.id)
        .await
        .expect("repeat confirmation is idempotent");
    assert_eq!(again.status, OrderStatus::Confirmed);

    fixture.cleanup().await;
}

#[actix_web::test]
async fn webhook_reconciliation_checks_txid_and_amount() {
    let mut fixture = OrderFixture::new(100_000).await;
    let product = fixture.create_product(1000, 20, 10).await;
    let placement = fixture
        .service()
        .place_order(
            fixture.member_id,
            OrderPaymentMethod::Pix,
            vec![PlaceOrderItem {
                product_id: product.id,
                quantity: 1,
            }],
            fixture.user_id,
        )
        .await
        .expect("pix order");
    let code = placement.order.pickup_code.clone();

    let mismatch = fixture
        .service()
        .confirm_pix_by_txid(&code, Some(999))
        .await;
    assert!(mismatch.is_err(), "a divergent amount must not confirm");
    assert_eq!(
        fixture.order_status(placement.order.id).await,
        OrderStatus::Open
    );
    assert_eq!(
        fixture.payment_status_for_order(placement.order.id).await,
        PaymentStatus::Pending
    );

    // The provider may echo the txid in lower case; the core normalizes it.
    let confirmed = fixture
        .service()
        .confirm_pix_by_txid(&code.to_lowercase(), Some(800))
        .await
        .expect("matching amount confirms");
    assert_eq!(confirmed.status, OrderStatus::Confirmed);

    assert!(
        fixture
            .service()
            .confirm_pix_by_txid("UNKNOWN0", None)
            .await
            .is_err(),
        "unknown txid must not confirm anything"
    );

    fixture.cleanup().await;
}

#[actix_web::test]
async fn pickup_by_code_normalizes_input_and_transitions() {
    let mut fixture = OrderFixture::new(100_000).await;
    let product = fixture.create_product(1000, 20, 10).await;
    let placement = fixture
        .service()
        .place_order(
            fixture.member_id,
            OrderPaymentMethod::Upfront,
            vec![PlaceOrderItem {
                product_id: product.id,
                quantity: 1,
            }],
            fixture.user_id,
        )
        .await
        .expect("order");
    let code = placement.order.pickup_code.clone();

    let picked_up = fixture
        .service()
        .pickup_by_code(&format!("  {} ", code.to_lowercase()))
        .await
        .expect("pickup by code");
    assert_eq!(picked_up.status, OrderStatus::PickedUp);

    assert!(
        fixture.service().pickup_by_code(&code).await.is_err(),
        "a second pickup must be rejected"
    );
    assert!(
        fixture.service().pickup_by_code("ZZNOPE99").await.is_err(),
        "an unknown code must be rejected"
    );

    fixture.cleanup().await;
}

#[actix_web::test]
async fn cancelling_a_pix_order_marks_the_pending_payment_failed() {
    let mut fixture = OrderFixture::new(100_000).await;
    let product = fixture.create_product(1000, 20, 10).await;
    let placement = fixture
        .service()
        .place_order(
            fixture.member_id,
            OrderPaymentMethod::Pix,
            vec![PlaceOrderItem {
                product_id: product.id,
                quantity: 1,
            }],
            fixture.user_id,
        )
        .await
        .expect("pix order");

    fixture
        .service()
        .cancel_order(placement.order.id, fixture.user_id)
        .await
        .expect("cancel");

    assert_eq!(
        fixture.payment_status_for_order(placement.order.id).await,
        PaymentStatus::Failed
    );

    fixture.cleanup().await;
}

#[actix_web::test]
async fn ttl_job_cancels_only_expired_open_orders_and_reverses_everything() {
    let mut fixture = OrderFixture::new(100_000).await;
    let rice = fixture.create_product(1000, 20, 10).await;
    let beans = fixture.create_product(1000, 20, 10).await;

    let old_upfront = fixture
        .service()
        .place_order(
            fixture.member_id,
            OrderPaymentMethod::Upfront,
            vec![PlaceOrderItem {
                product_id: rice.id,
                quantity: 2,
            }],
            fixture.user_id,
        )
        .await
        .expect("old upfront order");
    let recent_upfront = fixture
        .service()
        .place_order(
            fixture.member_id,
            OrderPaymentMethod::Upfront,
            vec![PlaceOrderItem {
                product_id: rice.id,
                quantity: 1,
            }],
            fixture.user_id,
        )
        .await
        .expect("recent upfront order");
    let old_credit = fixture
        .service()
        .place_order(
            fixture.member_id,
            OrderPaymentMethod::MutualCredit,
            vec![PlaceOrderItem {
                product_id: beans.id,
                quantity: 1,
            }],
            fixture.user_id,
        )
        .await
        .expect("old credit order");

    assert_eq!(fixture.stock_of(rice.id).await, 7);
    assert_eq!(fixture.stock_of(beans.id).await, 9);
    assert_eq!(fixture.ledger_balance().await, -800);

    fixture.backdate_order_hours(old_upfront.order.id, 25).await;
    fixture.backdate_order_hours(old_credit.order.id, 25).await;

    let cancelled = fixture
        .service()
        .cancel_expired_open_orders(time::Duration::hours(24))
        .await
        .expect("ttl run");
    // The job also sweeps expired Open orders left in the shared test
    // database by interrupted runs of other suites, so only assert the
    // minimum: both backdated orders of this fixture must be cancelled.
    assert!(
        cancelled >= 2,
        "the two backdated orders must be cancelled, got {cancelled}"
    );

    assert_eq!(
        fixture.order_status(old_upfront.order.id).await,
        OrderStatus::Cancelled
    );
    assert_eq!(
        fixture.order_status(old_credit.order.id).await,
        OrderStatus::Cancelled
    );
    assert_eq!(
        fixture.order_status(recent_upfront.order.id).await,
        OrderStatus::Open
    );
    assert_eq!(
        fixture.stock_of(rice.id).await,
        9,
        "old quantity returns, recent reservation stays"
    );
    assert_eq!(
        fixture.stock_of(beans.id).await,
        10,
        "credit order stock is returned"
    );
    assert_eq!(
        fixture.ledger_balance().await,
        0,
        "the TTL cancellation reverses the credit debit"
    );

    let second_run = fixture
        .service()
        .cancel_expired_open_orders(time::Duration::hours(24))
        .await
        .expect("second ttl run");
    assert_eq!(second_run, 0, "no expired order remains");

    fixture.cleanup().await;
}
