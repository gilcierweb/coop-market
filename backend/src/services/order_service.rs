//! Order placement domain service.
//!
//! Placement is the one transaction that touches the order aggregate, stock
//! and mutual credit together: it copies the member's unit onto the order
//! (the order's unit never changes), snapshots the cooperative unit price on
//! every item, recalculates the total in Rust, reserves stock and, for mutual
//! credit orders, posts the purchase debit. Any failure rolls the whole
//! placement back, so a rejected credit cannot leave reserved stock or an
//! empty order behind.

use diesel::{ExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::{financial_entries, members, order_items, orders, products};
use crate::errors::{AppError, AppResult};
use crate::models::financial_entry::FinancialEntryType;
use crate::models::member::Member;
use crate::models::order::{NewOrder, Order, OrderPaymentMethod, OrderStatus};
use crate::models::order_item::{NewOrderItem, OrderItem};
use crate::models::product::{Product, ProductStatus};
use crate::models::stock_movement::StockMovementType;
use crate::services::inventory_service::record_movement_on_conn;
use crate::services::mutual_credit_service::{post_normal_on_conn, reverse_on_conn};

/// One requested line: a product and a positive quantity.
#[derive(Debug, Clone)]
pub struct PlaceOrderItem {
    pub product_id: Uuid,
    pub quantity: i32,
}

/// The created order with its persisted items.
#[derive(Debug, Clone, serde::Serialize, utoipa::ToSchema)]
pub struct OrderPlacement {
    pub order: Order,
    pub items: Vec<OrderItem>,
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

pub struct OrderService {
    db: DBPool,
}

impl OrderService {
    pub fn new(db: DBPool) -> Self {
        Self { db }
    }

    /// Places an open order and performs its stock/credit side effects
    /// atomically. `created_by` is the acting user recorded on movements and
    /// financial entries.
    pub async fn place_order(
        &self,
        member_id: Uuid,
        payment_method: OrderPaymentMethod,
        items: Vec<PlaceOrderItem>,
        created_by: Uuid,
    ) -> AppResult<OrderPlacement> {
        validate_request(&items)?;

        self.db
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
                    };
                    let mut order = diesel::insert_into(orders::table)
                        .values(&new_order)
                        .returning(Order::as_returning())
                        .get_result(conn)
                        .await?;

                    let mut persisted_items = Vec::with_capacity(items.len());
                    let mut total_amount_cents = 0_i64;

                    for line in &items {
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
                        let unit_price_cents = product
                            .member_price_cents
                            .unwrap_or(product.market_price_cents);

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
                            created_by,
                            None,
                        )
                        .await?;
                    }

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
                    })
                })
            })
            .await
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
        self.db
            .run_transaction(move |conn| {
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
                            Some("order cancelled".to_string()),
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

                        reverse_on_conn(
                            conn,
                            debit.id,
                            created_by,
                            Some("order cancelled".to_string()),
                        )
                        .await?;
                    }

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
