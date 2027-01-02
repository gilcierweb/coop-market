//! Supplier quote aggregate detail.
//!
//! Administrators reading a supplier quote need the business context, not the
//! raw foreign keys: who is the supplier, which purchase request it answers,
//! and every requested product with its quoted unit price. The aggregate is
//! assembled here in one transaction so the screen never renders nested UUIDs
//! or missing joins.

use std::collections::HashMap;

use diesel::{ExpressionMethods, OptionalExtension, QueryDsl};
use diesel_async::RunQueryDsl;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::{
    products, profiles, purchase_request_items, purchase_requests, supplier_quote_items,
    supplier_quotes, suppliers,
};
use crate::errors::{AppError, AppResult};
use crate::models::product::UnitOfMeasure;
use crate::models::purchase_request::PurchaseRequest;
use crate::models::purchase_request_item::PurchaseRequestItem;
use crate::models::supplier::Supplier;
use crate::models::supplier_quote::SupplierQuote;
use crate::models::supplier_quote_item::SupplierQuoteItem;

/// One requested purchase line together with the supplier's quote for it.
///
/// `unit_price_cents` and `line_total_cents` stay `None` when the supplier did
/// not quote that line, so the screen can flag the missing price instead of
/// showing a misleading zero.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct SupplierQuoteDetailItem {
    pub purchase_request_item_id: Uuid,
    pub quote_item_id: Option<Uuid>,
    pub product_id: Uuid,
    pub product_name: String,
    pub unit_of_measure: UnitOfMeasure,
    pub requested_quantity: i32,
    pub unit_price_cents: Option<i64>,
    pub line_total_cents: Option<i64>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct SupplierQuoteDetailResponse {
    pub quote: SupplierQuote,
    pub supplier: Supplier,
    pub purchase_request: PurchaseRequest,
    /// Display name of the user who opened the purchase request, when the
    /// account has a profile name. The screen falls back to its empty value.
    pub requester_name: Option<String>,
    pub items: Vec<SupplierQuoteDetailItem>,
    /// Sum of the quoted lines; unquoted lines do not contribute.
    pub quoted_total_cents: i64,
}

pub struct SupplierQuoteService {
    db: DBPool,
}

impl SupplierQuoteService {
    pub fn new(db: DBPool) -> Self {
        Self { db }
    }

    pub async fn detail(&self, quote_id: Uuid) -> AppResult<SupplierQuoteDetailResponse> {
        self.db
            .run_transaction(move |conn| {
                Box::pin(async move {
                    let quote = supplier_quotes::table
                        .find(quote_id)
                        .first::<SupplierQuote>(conn)
                        .await
                        .map_err(|error| AppError::from_diesel(error, "SupplierQuote"))?;

                    let supplier = suppliers::table
                        .find(quote.supplier_id)
                        .first::<Supplier>(conn)
                        .await
                        .map_err(|error| AppError::from_diesel(error, "Supplier"))?;

                    let purchase_request = purchase_requests::table
                        .find(quote.purchase_request_id)
                        .first::<PurchaseRequest>(conn)
                        .await
                        .map_err(|error| AppError::from_diesel(error, "PurchaseRequest"))?;

                    let requester_name = profiles::table
                        .filter(profiles::user_id.eq(purchase_request.created_by))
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

                    let request_items = purchase_request_items::table
                        .filter(
                            purchase_request_items::purchase_request_id
                                .eq(quote.purchase_request_id),
                        )
                        .load::<PurchaseRequestItem>(conn)
                        .await?;

                    let product_ids: Vec<Uuid> =
                        request_items.iter().map(|item| item.product_id).collect();
                    let products_by_id: HashMap<Uuid, (String, UnitOfMeasure)> = products::table
                        .filter(products::id.eq_any(&product_ids))
                        .select((products::id, products::name, products::unit_of_measure))
                        .load::<(Uuid, String, UnitOfMeasure)>(conn)
                        .await?
                        .into_iter()
                        .map(|(id, name, unit_of_measure)| (id, (name, unit_of_measure)))
                        .collect();

                    let quote_items_by_request_item: HashMap<Uuid, SupplierQuoteItem> =
                        supplier_quote_items::table
                            .filter(supplier_quote_items::quote_id.eq(quote.id))
                            .load::<SupplierQuoteItem>(conn)
                            .await?
                            .into_iter()
                            .map(|item| (item.purchase_request_item_id, item))
                            .collect();

                    let mut items: Vec<SupplierQuoteDetailItem> = request_items
                        .into_iter()
                        .map(|request_item| {
                            let product = products_by_id.get(&request_item.product_id);
                            let quote_item = quote_items_by_request_item.get(&request_item.id);
                            let line_total_cents = quote_item.map(|quoted| {
                                i64::from(request_item.quantity) * quoted.unit_price_cents
                            });
                            SupplierQuoteDetailItem {
                                purchase_request_item_id: request_item.id,
                                quote_item_id: quote_item.map(|quoted| quoted.id),
                                product_id: request_item.product_id,
                                product_name: product
                                    .map(|(name, _)| name.clone())
                                    .unwrap_or_default(),
                                unit_of_measure: product.map(|(_, unit)| *unit).unwrap_or_default(),
                                requested_quantity: request_item.quantity,
                                unit_price_cents: quote_item.map(|quoted| quoted.unit_price_cents),
                                line_total_cents,
                            }
                        })
                        .collect();
                    items.sort_by(|left, right| left.product_name.cmp(&right.product_name));

                    let quoted_total_cents =
                        items.iter().filter_map(|item| item.line_total_cents).sum();

                    Ok(SupplierQuoteDetailResponse {
                        quote,
                        supplier,
                        purchase_request,
                        requester_name,
                        items,
                        quoted_total_cents,
                    })
                })
            })
            .await
    }
}
