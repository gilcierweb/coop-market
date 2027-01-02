//! Inventory domain service.
//!
//! `products.stock_quantity` is the cached balance of append-only
//! `stock_movements`. Every movement inserts its row and moves the product
//! balance in one transaction, with the product row locked so concurrent
//! reservations cannot oversell. The signed change and the movement types
//! live on `StockMovement`; this service owns the transaction, the
//! non-negative stock rule and the minimum-stock signal.

use diesel::{ExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use rust_i18n::t;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::{products, stock_movements};
use crate::errors::{AppError, AppResult};
use crate::models::product::{Product, ProductStatus};
use crate::models::stock_movement::{NewStockMovement, StockMovement, StockMovementType};

/// A committed movement together with the resulting product balance and the
/// low-stock flag the future alert job consumes.
#[derive(Debug, Clone)]
pub struct StockMovementResult {
    pub movement: StockMovement,
    pub product: Product,
    pub below_minimum: bool,
}

pub struct InventoryService {
    db: DBPool,
}

/// Maximum reference note length accepted for a manual movement.
pub const REFERENCE_NOTE_MAX_CHARS: usize = 500;

impl InventoryService {
    pub fn new(db: DBPool) -> Self {
        Self { db }
    }

    /// Records a supplier receipt (stock in).
    pub async fn receive_stock(
        &self,
        product_id: Uuid,
        quantity: i32,
        created_by: Uuid,
        reference_note: Option<String>,
    ) -> AppResult<StockMovementResult> {
        self.record_manual(
            product_id,
            StockMovementType::PurchaseReceipt,
            quantity,
            created_by,
            reference_note,
        )
        .await
    }

    /// Records a movement an administrator can create by hand: a supplier
    /// receipt or a stock adjustment. The reservation types belong to the
    /// order lifecycle and are refused here.
    pub async fn record_manual(
        &self,
        product_id: Uuid,
        movement_type: StockMovementType,
        quantity: i32,
        created_by: Uuid,
        reference_note: Option<String>,
    ) -> AppResult<StockMovementResult> {
        // The column is TEXT but the admin form caps the note at 500 chars;
        // enforce the same boundary on direct API callers.
        if reference_note
            .as_deref()
            .is_some_and(|note| note.chars().count() > REFERENCE_NOTE_MAX_CHARS)
        {
            return Err(AppError::Validation(
                t!("admin.stock_movements.validation.note_too_long").into_owned(),
            ));
        }
        if !matches!(
            movement_type,
            StockMovementType::PurchaseReceipt
                | StockMovementType::AdjustmentIn
                | StockMovementType::AdjustmentOut
        ) {
            return Err(AppError::Validation(
                t!("admin.stock_movements.validation.type_not_manual").into_owned(),
            ));
        }
        self.record(
            product_id,
            movement_type,
            quantity,
            None,
            None,
            created_by,
            reference_note,
        )
        .await
    }

    /// Reserves stock for a confirmed order (stock out). The order reference
    /// is optional at this layer so the stock ledger stays usable in tests and
    /// manual flows; the order service always supplies the real order id.
    pub async fn reserve_for_order(
        &self,
        product_id: Uuid,
        quantity: i32,
        order_id: Option<Uuid>,
        created_by: Uuid,
        reference_note: Option<String>,
    ) -> AppResult<StockMovementResult> {
        self.record(
            product_id,
            StockMovementType::OrderReserved,
            quantity,
            order_id,
            None,
            created_by,
            reference_note,
        )
        .await
    }

    /// Returns previously reserved stock, for example when an order is
    /// cancelled before pickup (stock in).
    pub async fn release_for_order(
        &self,
        product_id: Uuid,
        quantity: i32,
        order_id: Option<Uuid>,
        created_by: Uuid,
        reference_note: Option<String>,
    ) -> AppResult<StockMovementResult> {
        self.record(
            product_id,
            StockMovementType::OrderReleased,
            quantity,
            order_id,
            None,
            created_by,
            reference_note,
        )
        .await
    }

    // The fields mirror the stock_movements row the movement appends.
    #[allow(clippy::too_many_arguments)]
    async fn record(
        &self,
        product_id: Uuid,
        movement_type: StockMovementType,
        quantity: i32,
        order_id: Option<Uuid>,
        purchase_request_id: Option<Uuid>,
        created_by: Uuid,
        reference_note: Option<String>,
    ) -> AppResult<StockMovementResult> {
        if quantity <= 0 {
            return Err(AppError::Validation(
                t!("admin.stock_movements.validation.quantity_positive").into_owned(),
            ));
        }

        self.db
            .run_transaction(move |conn| {
                Box::pin(record_movement_on_conn(
                    conn,
                    product_id,
                    movement_type,
                    quantity,
                    order_id,
                    purchase_request_id,
                    created_by,
                    reference_note,
                ))
            })
            .await
    }

    /// Active products whose cached stock is below their minimum threshold,
    /// optionally restricted to one unit.
    pub async fn low_stock_products(&self, unit_id: Option<Uuid>) -> AppResult<Vec<Product>> {
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    let mut query = products::table
                        .into_boxed()
                        .filter(products::stock_quantity.lt(products::min_stock_quantity))
                        .filter(products::status.eq(ProductStatus::Active.as_i16()));

                    if let Some(unit) = unit_id {
                        query = query.filter(products::unit_id.eq(unit));
                    }

                    query
                        .order(products::name.asc())
                        .load::<Product>(conn)
                        .await
                })
            })
            .await
            .map_err(AppError::Database)
    }
}

/// Movement core that runs on a caller-provided connection. The order service
/// calls this inside its own transaction so an order, its items, stock
/// movements and the credit posting commit or roll back together.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn record_movement_on_conn(
    conn: &mut diesel_async::AsyncPgConnection,
    product_id: Uuid,
    movement_type: StockMovementType,
    quantity: i32,
    order_id: Option<Uuid>,
    purchase_request_id: Option<Uuid>,
    created_by: Uuid,
    reference_note: Option<String>,
) -> AppResult<StockMovementResult> {
    let product = products::table
        .find(product_id)
        .for_update()
        .first::<Product>(conn)
        .await
        .map_err(|error| AppError::from_diesel(error, "Product"))?;

    let new_movement = NewStockMovement {
        product_id,
        movement_type,
        quantity,
        order_id,
        purchase_request_id,
        reference_note,
        created_by,
    };
    let movement = diesel::insert_into(stock_movements::table)
        .values(&new_movement)
        .returning(StockMovement::as_returning())
        .get_result(conn)
        .await?;

    // checked_add keeps an extreme client-supplied quantity from panicking in
    // debug builds or wrapping into a bogus balance in release builds. The
    // movement row inserted above is rolled back with the transaction on Err.
    let new_quantity = product
        .stock_quantity
        .checked_add(movement.delta_quantity())
        .ok_or_else(|| {
            AppError::Validation(
                t!("admin.stock_movements.validation.quantity_overflow").into_owned(),
            )
        })?;
    if new_quantity < 0 {
        return Err(AppError::Validation(
            t!("admin.stock_movements.validation.insufficient_stock").into_owned(),
        ));
    }

    let updated_product = diesel::update(products::table.find(product_id))
        .set((
            products::stock_quantity.eq(new_quantity),
            products::updated_at.eq(OffsetDateTime::now_utc()),
        ))
        .returning(Product::as_returning())
        .get_result(conn)
        .await?;

    let below_minimum = updated_product.stock_quantity < updated_product.min_stock_quantity;

    Ok(StockMovementResult {
        movement,
        product: updated_product,
        below_minimum,
    })
}
