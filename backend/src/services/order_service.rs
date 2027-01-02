//! Order placement domain service.
//!
//! Placement is the one transaction that touches the order aggregate, stock
//! and mutual credit together: it copies the member's unit onto the order
//! (the order's unit never changes), snapshots the cooperative unit price on
//! every item, recalculates the total in Rust, reserves stock and, for mutual
//! credit orders, posts the purchase debit. Any failure rolls the whole
//! placement back, so a rejected credit cannot leave reserved stock or an
//! empty order behind.

use diesel::{ExpressionMethods, JoinOnDsl, OptionalExtension, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::{
    financial_entries, members, order_items, orders, payments, products, profiles, units,
};
use crate::errors::{AppError, AppResult};
use crate::models::financial_entry::FinancialEntryType;
use crate::models::member::Member;
use crate::models::order::{NewOrder, Order, OrderPaymentMethod, OrderStatus};
use crate::models::order_item::{NewOrderItem, OrderItem};
use crate::models::payment::{NewPayment, Payment, PaymentMethod, PaymentPurpose, PaymentStatus};
use crate::models::product::{Product, ProductStatus};
use crate::models::stock_movement::StockMovementType;
use crate::models::unit::Unit;
use crate::services::inventory_service::record_movement_on_conn;
use crate::services::mutual_credit_service::{post_normal_on_conn, reverse_on_conn};
use crate::services::pix_brcode::{PixCharge, PixSettings, build_br_code};

/// Alphabet without the easily confused I, L, O and U (Crockford base32).
const PICKUP_CODE_ALPHABET: &[u8] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const PICKUP_CODE_LENGTH: usize = 8;
/// A collision on the unique pickup index retries the whole placement with a
/// fresh code. Collisions are astronomically unlikely, but the retry keeps the
/// unique index from surfacing as a raw 500.
const PICKUP_CODE_MAX_ATTEMPTS: usize = 5;

/// Generates a fresh pickup code. Shared with the raw admin CRUD create and
/// the seeder so the unique NOT NULL column never depends on the client.
pub fn generate_pickup_code() -> String {
    use rand::Rng;
    let mut rng = rand::thread_rng();
    (0..PICKUP_CODE_LENGTH)
        .map(|_| {
            let index = rng.gen_range(0..PICKUP_CODE_ALPHABET.len());
            PICKUP_CODE_ALPHABET[index] as char
        })
        .collect()
}

fn is_pickup_code_violation(error: &AppError) -> bool {
    matches!(
        error,
        AppError::Database(diesel::result::Error::DatabaseError(
            diesel::result::DatabaseErrorKind::UniqueViolation,
            info,
        )) if info.constraint_name() == Some("idx_orders_pickup_code")
    )
}

/// One requested line: a product and a positive quantity.
#[derive(Debug, Clone)]
pub struct PlaceOrderItem {
    pub product_id: Uuid,
    pub quantity: i32,
}

/// Pix charge data returned right after placement. The BR Code is generated
/// from the persisted total and the order pickup code (used as txid), so the
/// member can pay immediately and the detail endpoint can regenerate it.
#[derive(Debug, Clone, serde::Serialize, utoipa::ToSchema)]
pub struct PixPaymentInfo {
    pub payment_id: Uuid,
    pub txid: String,
    pub br_code: String,
    pub amount_cents: i64,
}

/// The created order with its persisted items.
#[derive(Debug, Clone, serde::Serialize, utoipa::ToSchema)]
pub struct OrderPlacement {
    pub order: Order,
    pub items: Vec<OrderItem>,
    pub pix: Option<PixPaymentInfo>,
}

/// Pix payment state embedded in the member order detail. The BR Code is only
/// present while the payment is still pending; a confirmed payment renders a
/// receipt instead of a payable code.
#[derive(Debug, Clone, serde::Serialize, utoipa::ToSchema)]
pub struct PortalPixPayment {
    pub payment_id: Uuid,
    pub status: PaymentStatus,
    pub txid: String,
    pub br_code: Option<String>,
    pub amount_cents: i64,
    #[serde(with = "crate::utils::wire_time::option")]
    pub paid_at: Option<OffsetDateTime>,
}

/// One order line enriched with the product name for member-facing receipts.
/// The raw `OrderItem` only carries a product id, which the portal must not
/// render to members.
#[derive(Debug, Clone, serde::Serialize, utoipa::ToSchema)]
pub struct OrderItemDetail {
    pub id: Uuid,
    pub product_id: Uuid,
    pub product_name: String,
    pub quantity: i32,
    pub unit_price_cents: i64,
    pub line_total_cents: i64,
}

/// Aggregated order detail for admin screens: order plus resolved member,
/// unit, display name, and enriched items.
#[derive(Debug, Clone, serde::Serialize, utoipa::ToSchema)]
pub struct OrderDetailResponse {
    pub order: Order,
    pub member: Member,
    pub unit: Unit,
    /// Display name of the member's user profile, when available.
    pub member_name: Option<String>,
    pub items: Vec<OrderItemDetail>,
}

pub struct OrderService {
    db: DBPool,
    pix: PixSettings,
}

impl OrderService {
    pub fn new(db: DBPool, pix: PixSettings) -> Self {
        Self { db, pix }
    }

    /// Places an open order and performs its stock/credit side effects
    /// atomically. `created_by` is the acting user recorded on movements and
    /// financial entries. Every order receives a unique pickup code; a Pix
    /// order also gets a pending payment row and its BR Code payload.
    pub async fn place_order(
        &self,
        member_id: Uuid,
        payment_method: OrderPaymentMethod,
        items: Vec<PlaceOrderItem>,
        created_by: Uuid,
    ) -> AppResult<OrderPlacement> {
        validate_request(&items)?;

        if payment_method == OrderPaymentMethod::Pix && !self.pix.is_configured() {
            return Err(AppError::ServiceUnavailable(
                "Pix payments are not configured for this cooperative".to_string(),
            ));
        }

        let mut last_code_violation: Option<AppError> = None;

        for _attempt in 0..PICKUP_CODE_MAX_ATTEMPTS {
            let pickup_code = generate_pickup_code();
            let pix_settings = self.pix.clone();
            let attempt_items = items.clone();

            let result = self
                .db
                .run_transaction(move |conn| {
                    Box::pin(async move {
                        let member = members::table
                            .find(member_id)
                            .first::<Member>(conn)
                            .await
                            .map_err(|error| AppError::from_diesel(error, "Member"))?;

                        // The order owns a copy of the member's unit; no route may
                        // change orders.unit_id afterwards.
                        let new_order = NewOrder {
                            member_id,
                            unit_id: member.unit_id,
                            status: OrderStatus::Open,
                            payment_method,
                            pickup_code: pickup_code.clone(),
                        };
                        let mut order = diesel::insert_into(orders::table)
                            .values(&new_order)
                            .returning(Order::as_returning())
                            .get_result(conn)
                            .await?;

                        let mut persisted_items = Vec::with_capacity(attempt_items.len());
                        let mut total_amount_cents = 0_i64;

                        for line in &attempt_items {
                            let product = products::table
                                .find(line.product_id)
                                .for_update()
                                .first::<Product>(conn)
                                .await
                                .map_err(|error| AppError::from_diesel(error, "Product"))?;

                            if product.status != ProductStatus::Active {
                                return Err(AppError::Validation(
                                    "cannot order an inactive product".to_string(),
                                ));
                            }
                            if product.unit_id != member.unit_id {
                                return Err(AppError::Validation(
                                    "product belongs to a different unit".to_string(),
                                ));
                            }

                            // Snapshot the cooperative price at placement time so
                            // later price changes do not rewrite this order.
                            let unit_price_cents = product.member_price_cents();

                            let new_item = NewOrderItem {
                                order_id: order.id,
                                product_id: product.id,
                                quantity: line.quantity,
                                unit_price_cents,
                            };
                            let item = diesel::insert_into(order_items::table)
                                .values(&new_item)
                                .returning(OrderItem::as_returning())
                                .get_result(conn)
                                .await?;

                            // Decrements stock through the same movement rule the
                            // inventory service uses; a negative balance aborts.
                            record_movement_on_conn(
                                conn,
                                product.id,
                                StockMovementType::OrderReserved,
                                line.quantity,
                                Some(order.id),
                                None,
                                created_by,
                                None,
                            )
                            .await?;

                            total_amount_cents += item.line_total_cents();
                            persisted_items.push(item);
                        }

                        if payment_method == OrderPaymentMethod::MutualCredit {
                            // The credit core locks the ledger and enforces the
                            // limit against the order total; failure rolls the
                            // whole placement back.
                            post_normal_on_conn(
                                conn,
                                member_id,
                                FinancialEntryType::PurchaseDebit,
                                total_amount_cents,
                                Some(order.id),
                                None,
                                None,
                                created_by,
                                None,
                            )
                            .await?;
                        }

                        // Pix is a manual transfer: the order is born Open with a
                        // pending payment; administrative confirmation (or the
                        // PSP webhook) advances it to Confirmed.
                        let pix = if payment_method == OrderPaymentMethod::Pix {
                            let new_payment = NewPayment {
                                member_id,
                                purpose: PaymentPurpose::Order,
                                order_id: Some(order.id),
                                capital_share_id: None,
                                amount_cents: total_amount_cents,
                                method: PaymentMethod::Pix,
                                status: PaymentStatus::Pending,
                                gateway_reference: Some(pickup_code.clone()),
                                paid_at: None,
                            };
                            let payment = diesel::insert_into(payments::table)
                                .values(&new_payment)
                                .returning(Payment::as_returning())
                                .get_result(conn)
                                .await?;

                            let charge = PixCharge {
                                key: &pix_settings.key,
                                merchant_name: &pix_settings.merchant_name,
                                merchant_city: &pix_settings.merchant_city,
                                amount_cents: total_amount_cents,
                                txid: &pickup_code,
                            };
                            let br_code = build_br_code(&charge).map_err(AppError::Validation)?;

                            Some(PixPaymentInfo {
                                payment_id: payment.id,
                                txid: pickup_code.clone(),
                                br_code,
                                amount_cents: total_amount_cents,
                            })
                        } else {
                            None
                        };

                        order = diesel::update(orders::table.find(order.id))
                            .set((
                                orders::total_amount_cents.eq(total_amount_cents),
                                orders::updated_at.eq(OffsetDateTime::now_utc()),
                            ))
                            .returning(Order::as_returning())
                            .get_result(conn)
                            .await?;

                        Ok(OrderPlacement {
                            order,
                            items: persisted_items,
                            pix,
                        })
                    })
                })
                .await;

            match result {
                Ok(placement) => return Ok(placement),
                Err(error) if is_pickup_code_violation(&error) => {
                    // A different code is generated on the next attempt.
                    last_code_violation = Some(error);
                    continue;
                },
                Err(error) => return Err(error),
            }
        }

        Err(last_code_violation.unwrap_or_else(|| {
            AppError::Internal("pickup code generation exhausted its attempts".to_string())
        }))
    }

    /// Reads an order's lines with their product names in two queries: one for
    /// the items and one batch lookup for the products. A product removed from
    /// the catalog still keeps its order line; its name falls back to an empty
    /// string and the frontend renders a generic label.
    pub async fn list_item_details(&self, order_id: Uuid) -> AppResult<Vec<OrderItemDetail>> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    let items = order_items::table
                        .filter(order_items::order_id.eq(order_id))
                        .order(order_items::created_at.asc())
                        .load::<OrderItem>(conn)
                        .await?;

                    if items.is_empty() {
                        return Ok(Vec::new());
                    }

                    let product_ids: Vec<Uuid> = items.iter().map(|item| item.product_id).collect();
                    let named_products = products::table
                        .filter(products::id.eq_any(product_ids))
                        .select((products::id, products::name))
                        .load::<(Uuid, String)>(conn)
                        .await?;
                    let names: std::collections::HashMap<Uuid, String> =
                        named_products.into_iter().collect();

                    Ok(items
                        .into_iter()
                        .map(|item| {
                            let line_total_cents = item.line_total_cents();
                            OrderItemDetail {
                                id: item.id,
                                product_id: item.product_id,
                                product_name: names
                                    .get(&item.product_id)
                                    .cloned()
                                    .unwrap_or_default(),
                                quantity: item.quantity,
                                unit_price_cents: item.unit_price_cents,
                                line_total_cents,
                            }
                        })
                        .collect())
                })
            })
            .await
            .map_err(AppError::Database)
    }

    /// Cancels an open order before pickup: returns reserved stock and, for
    /// mutual-credit orders, reverses the purchase debit. The compensation
    /// shares the cancellation transaction, so a failed reversal leaves the
    /// order open.
    pub async fn cancel_order(&self, order_id: Uuid, created_by: Uuid) -> AppResult<Order> {
        self.cancel_order_with_reason(order_id, created_by, "order cancelled")
            .await
    }

    /// Same cancellation core with a caller-supplied audit note. The TTL job
    /// uses it to distinguish automatic expiry from a member cancellation.
    pub async fn cancel_order_with_reason(
        &self,
        order_id: Uuid,
        created_by: Uuid,
        reason: &str,
    ) -> AppResult<Order> {
        let reason = reason.to_string();
        self.db
            .run_transaction(move |conn| {
                let reason = reason.clone();
                Box::pin(async move {
                    let order = orders::table
                        .find(order_id)
                        .for_update()
                        .first::<Order>(conn)
                        .await
                        .map_err(|error| AppError::from_diesel(error, "Order"))?;

                    if order.status != OrderStatus::Open {
                        return Err(AppError::Validation(
                            "only open orders can be cancelled".to_string(),
                        ));
                    }

                    let items = order_items::table
                        .filter(order_items::order_id.eq(order_id))
                        .load::<OrderItem>(conn)
                        .await?;

                    for item in &items {
                        record_movement_on_conn(
                            conn,
                            item.product_id,
                            StockMovementType::OrderReleased,
                            item.quantity,
                            Some(order_id),
                            None,
                            created_by,
                            Some(reason.clone()),
                        )
                        .await?;
                    }

                    if order.payment_method == OrderPaymentMethod::MutualCredit {
                        let debit = financial_entries::table
                            .filter(financial_entries::order_id.eq(order_id))
                            .filter(
                                financial_entries::entry_type
                                    .eq(FinancialEntryType::PurchaseDebit.as_i16()),
                            )
                            .first::<crate::models::financial_entry::FinancialEntry>(conn)
                            .await
                            .map_err(|error| AppError::from_diesel(error, "FinancialEntry"))?;

                        reverse_on_conn(conn, debit.id, created_by, Some(reason.clone())).await?;
                    }

                    // A pending manual Pix charge dies with the order so the
                    // finance queue never shows a payable cancelled order.
                    diesel::update(
                        payments::table
                            .filter(payments::order_id.eq(order_id))
                            .filter(payments::status.eq(PaymentStatus::Pending)),
                    )
                    .set(payments::status.eq(PaymentStatus::Failed))
                    .execute(conn)
                    .await?;

                    let cancelled = diesel::update(orders::table.find(order_id))
                        .set((
                            orders::status.eq(OrderStatus::Cancelled),
                            orders::updated_at.eq(OffsetDateTime::now_utc()),
                        ))
                        .returning(Order::as_returning())
                        .get_result(conn)
                        .await?;

                    Ok(cancelled)
                })
            })
            .await
    }

    /// Resolves a member-facing pickup code to its order and advances the
    /// order to PickedUp. Used by the counter pickup endpoint.
    pub async fn pickup_by_code(&self, code: &str) -> AppResult<Order> {
        let normalized = code.trim().to_ascii_uppercase();
        if normalized.is_empty() {
            return Err(AppError::Validation("pickup code is required".to_string()));
        }

        let order_id = self
            .db
            .run(move |conn| {
                Box::pin(async move {
                    orders::table
                        .filter(orders::pickup_code.eq(&normalized))
                        .select(orders::id)
                        .first::<Uuid>(conn)
                        .await
                })
            })
            .await
            .map_err(|error| AppError::from_diesel(error, "Order"))?;

        self.mark_picked_up(order_id).await
    }

    /// Confirms a manual Pix payment and advances the order to Confirmed.
    /// Idempotent for orders already confirmed or picked up; a cancelled
    /// order can never be resurrected by a late confirmation.
    pub async fn confirm_pix_payment(&self, order_id: Uuid) -> AppResult<Order> {
        self.db
            .run_transaction(move |conn| {
                Box::pin(async move {
                    let order = orders::table
                        .find(order_id)
                        .for_update()
                        .first::<Order>(conn)
                        .await
                        .map_err(|error| AppError::from_diesel(error, "Order"))?;

                    match order.status {
                        OrderStatus::Confirmed | OrderStatus::PickedUp => return Ok(order),
                        OrderStatus::Cancelled => {
                            return Err(AppError::Validation(
                                "cannot confirm payment for a cancelled order".to_string(),
                            ));
                        },
                        OrderStatus::Open => {},
                    }

                    let payment = payments::table
                        .filter(payments::order_id.eq(order_id))
                        .filter(payments::method.eq(PaymentMethod::Pix))
                        .order(payments::created_at.desc())
                        .first::<Payment>(conn)
                        .await
                        .map_err(|error| AppError::from_diesel(error, "Payment"))?;

                    if payment.status == PaymentStatus::Pending {
                        diesel::update(payments::table.find(payment.id))
                            .set((
                                payments::status.eq(PaymentStatus::Confirmed),
                                payments::paid_at.eq(Some(OffsetDateTime::now_utc())),
                                payments::updated_at.eq(OffsetDateTime::now_utc()),
                            ))
                            .execute(conn)
                            .await?;
                    }

                    let confirmed = diesel::update(orders::table.find(order_id))
                        .set((
                            orders::status.eq(OrderStatus::Confirmed),
                            orders::updated_at.eq(OffsetDateTime::now_utc()),
                        ))
                        .returning(Order::as_returning())
                        .get_result(conn)
                        .await?;

                    Ok(confirmed)
                })
            })
            .await
    }

    /// Webhook/PSP reconciliation entry point: the Pix txid is the order
    /// pickup code stored as `payments.gateway_reference`. When the provider
    /// reports the amount, it must match the charge exactly.
    pub async fn confirm_pix_by_txid(
        &self,
        txid: &str,
        amount_cents: Option<i64>,
    ) -> AppResult<Order> {
        let reference = txid.trim().to_ascii_uppercase();
        if reference.is_empty() {
            return Err(AppError::Validation("pix txid is required".to_string()));
        }

        let payment = self
            .db
            .run(move |conn| {
                Box::pin(async move {
                    payments::table
                        .filter(payments::gateway_reference.eq(&reference))
                        .filter(payments::method.eq(PaymentMethod::Pix))
                        .first::<Payment>(conn)
                        .await
                })
            })
            .await
            .map_err(|error| AppError::from_diesel(error, "Payment"))?;

        if let Some(reported_amount) = amount_cents
            && reported_amount != payment.amount_cents
        {
            return Err(AppError::Validation(format!(
                "pix amount mismatch: expected {}, received {}",
                payment.amount_cents, reported_amount
            )));
        }

        let order_id = payment.order_id.ok_or_else(|| {
            AppError::Internal("pix payment is not linked to an order".to_string())
        })?;
        self.confirm_pix_payment(order_id).await
    }

    /// Builds the Pix block for the member order detail. Returns `None` for
    /// non-Pix orders and for Pix orders whose payment row is missing.
    pub async fn portal_pix_details(&self, order: &Order) -> AppResult<Option<PortalPixPayment>> {
        if order.payment_method != OrderPaymentMethod::Pix {
            return Ok(None);
        }

        let order_id = order.id;
        let payment = self
            .db
            .run(move |conn| {
                Box::pin(async move {
                    payments::table
                        .filter(payments::order_id.eq(order_id))
                        .order(payments::created_at.desc())
                        .first::<Payment>(conn)
                        .await
                        .optional()
                })
            })
            .await
            .map_err(AppError::Database)?;

        let Some(payment) = payment else {
            return Ok(None);
        };

        let br_code = if payment.status == PaymentStatus::Pending && self.pix.is_configured() {
            let charge = PixCharge {
                key: &self.pix.key,
                merchant_name: &self.pix.merchant_name,
                merchant_city: &self.pix.merchant_city,
                amount_cents: payment.amount_cents,
                txid: &order.pickup_code,
            };
            Some(build_br_code(&charge).map_err(AppError::Internal)?)
        } else {
            None
        };

        Ok(Some(PortalPixPayment {
            payment_id: payment.id,
            status: payment.status,
            txid: order.pickup_code.clone(),
            br_code,
            amount_cents: payment.amount_cents,
            paid_at: payment.paid_at,
        }))
    }

    /// Cancels every Open order older than `ttl`, reusing the same
    /// compensation core as a member cancellation. The stock/credit audit
    /// rows use the owning member's user id because those columns reference
    /// `users`; the movement note records that the TTL job acted. Orders that
    /// changed state between selection and cancellation are skipped.
    pub async fn cancel_expired_open_orders(&self, ttl: time::Duration) -> AppResult<u64> {
        let cutoff = OffsetDateTime::now_utc() - ttl;

        let expired = self
            .db
            .run(move |conn| {
                Box::pin(async move {
                    orders::table
                        .filter(orders::status.eq(OrderStatus::Open))
                        .filter(orders::created_at.lt(cutoff))
                        .select((orders::id, orders::member_id))
                        .load::<(Uuid, Uuid)>(conn)
                        .await
                })
            })
            .await
            .map_err(AppError::Database)?;

        if expired.is_empty() {
            return Ok(0);
        }

        let member_ids: Vec<Uuid> = expired.iter().map(|(_, member_id)| *member_id).collect();
        let owners = self
            .db
            .run(move |conn| {
                Box::pin(async move {
                    members::table
                        .filter(members::id.eq_any(member_ids))
                        .select((members::id, members::user_id))
                        .load::<(Uuid, Uuid)>(conn)
                        .await
                })
            })
            .await
            .map_err(AppError::Database)?;
        let owner_by_member: std::collections::HashMap<Uuid, Uuid> = owners.into_iter().collect();

        let mut cancelled = 0_u64;
        for (order_id, member_id) in expired {
            let Some(actor) = owner_by_member.get(&member_id).copied() else {
                // The audit rows reference `users`, so an order whose member
                // has no user row cannot be cancelled here. Surface it instead
                // of skipping silently so finance can reconcile the orphan.
                tracing::warn!(
                    event = "order_ttl.owner_missing",
                    order_id = %order_id,
                    member_id = %member_id,
                    "expired order skipped: member has no user row"
                );
                continue;
            };
            match self
                .cancel_order_with_reason(
                    order_id,
                    actor,
                    "order automatically cancelled after the open-order TTL",
                )
                .await
            {
                Ok(_) => cancelled += 1,
                // The order was confirmed, picked up or cancelled concurrently.
                Err(AppError::Validation(_)) => continue,
                // A single inconsistent order must not block the stock return
                // of every other expired order; the run logs it and moves on.
                Err(error) => {
                    tracing::warn!(
                        event = "order_ttl.cancel_failed",
                        order_id = %order_id,
                        error = %error,
                        "expired order could not be cancelled automatically"
                    );
                    continue;
                },
            }
        }

        Ok(cancelled)
    }

    /// Aggregated order detail for the admin screen: order, member, unit,
    /// resolved member name, and enriched line items. Assembled in one
    /// transaction so the screen never renders raw foreign keys.
    pub async fn detail(&self, order_id: Uuid) -> AppResult<OrderDetailResponse> {
        self.db
            .run_transaction(move |conn| {
                Box::pin(async move {
                    let order = orders::table
                        .find(order_id)
                        .first::<Order>(conn)
                        .await
                        .map_err(|error| AppError::from_diesel(error, "Order"))?;

                    let member = members::table
                        .find(order.member_id)
                        .first::<Member>(conn)
                        .await
                        .map_err(|error| AppError::from_diesel(error, "Member"))?;

                    let unit = units::table
                        .find(order.unit_id)
                        .first::<Unit>(conn)
                        .await
                        .map_err(|error| AppError::from_diesel(error, "Unit"))?;

                    let member_name = profiles::table
                        .filter(profiles::user_id.eq(member.user_id))
                        .select((
                            profiles::full_name,
                            profiles::first_name,
                            profiles::last_name,
                        ))
                        .first::<(Option<String>, Option<String>, Option<String>)>(conn)
                        .await
                        .optional()?
                        .and_then(|(full_name, first_name, last_name)| {
                            full_name
                                .filter(|name| !name.trim().is_empty())
                                .or_else(|| {
                                    let joined = [first_name, last_name]
                                        .into_iter()
                                        .flatten()
                                        .filter(|part| !part.trim().is_empty())
                                        .collect::<Vec<_>>()
                                        .join(" ");
                                    (!joined.is_empty()).then_some(joined)
                                })
                        });

                    let items = order_items::table
                        .filter(order_items::order_id.eq(order_id))
                        .inner_join(products::table.on(products::id.eq(order_items::product_id)))
                        .select((
                            order_items::id,
                            order_items::product_id,
                            products::name,
                            order_items::quantity,
                            order_items::unit_price_cents,
                        ))
                        .load::<(Uuid, Uuid, String, i32, i64)>(conn)
                        .await?;

                    let items = items
                        .into_iter()
                        .map(
                            |(id, product_id, product_name, quantity, unit_price_cents)| {
                                OrderItemDetail {
                                    id,
                                    product_id,
                                    product_name,
                                    quantity,
                                    unit_price_cents,
                                    line_total_cents: i64::from(quantity) * unit_price_cents,
                                }
                            },
                        )
                        .collect();

                    Ok(OrderDetailResponse {
                        order,
                        member,
                        unit,
                        member_name,
                        items,
                    })
                })
            })
            .await
    }

    /// Marks an open/confirmed order as picked up. Stock was already reserved
    /// at placement, so pickup only advances the state.
    pub async fn mark_picked_up(&self, order_id: Uuid) -> AppResult<Order> {
        self.db
            .run_transaction(move |conn| {
                Box::pin(async move {
                    let order = orders::table
                        .find(order_id)
                        .for_update()
                        .first::<Order>(conn)
                        .await
                        .map_err(|error| AppError::from_diesel(error, "Order"))?;

                    if !matches!(order.status, OrderStatus::Open | OrderStatus::Confirmed) {
                        return Err(AppError::Validation(
                            "only open or confirmed orders can be picked up".to_string(),
                        ));
                    }

                    let updated = diesel::update(orders::table.find(order_id))
                        .set((
                            orders::status.eq(OrderStatus::PickedUp),
                            orders::updated_at.eq(OffsetDateTime::now_utc()),
                        ))
                        .returning(Order::as_returning())
                        .get_result(conn)
                        .await?;

                    Ok(updated)
                })
            })
            .await
    }
}

fn validate_request(items: &[PlaceOrderItem]) -> AppResult<()> {
    if items.is_empty() {
        return Err(AppError::Validation(
            "an order must contain at least one item".to_string(),
        ));
    }
    for item in items {
        if item.quantity <= 0 {
            return Err(AppError::Validation(
                "order item quantity must be positive".to_string(),
            ));
        }
    }
    let mut product_ids = std::collections::HashSet::new();
    for item in items {
        if !product_ids.insert(item.product_id) {
            return Err(AppError::Validation(
                "a product cannot appear twice in one order".to_string(),
            ));
        }
    }
    Ok(())
}
