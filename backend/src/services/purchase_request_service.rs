//! Purchase request aggregate detail.
//!
//! The admin screen needs the request's business context (requester and the
//! requested products) instead of raw foreign keys.

use std::collections::HashMap;

use diesel::{ExpressionMethods, OptionalExtension, QueryDsl};
use diesel_async::RunQueryDsl;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::{products, profiles, purchase_request_items, purchase_requests};
use crate::errors::{AppError, AppResult};
use crate::models::product::UnitOfMeasure;
use crate::models::purchase_request::PurchaseRequest;
use crate::models::purchase_request_item::PurchaseRequestItem;

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PurchaseRequestDetailItem {
    pub purchase_request_item_id: Uuid,
    pub product_id: Uuid,
    pub product_name: String,
    pub unit_of_measure: UnitOfMeasure,
    pub requested_quantity: i32,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PurchaseRequestDetailResponse {
    pub request: PurchaseRequest,
    /// Display name of the user who opened the request, when available.
    pub requester_name: Option<String>,
    pub items: Vec<PurchaseRequestDetailItem>,
}

pub struct PurchaseRequestService {
    db: DBPool,
}

impl PurchaseRequestService {
    pub fn new(db: DBPool) -> Self {
        Self { db }
    }

    pub async fn detail(&self, request_id: Uuid) -> AppResult<PurchaseRequestDetailResponse> {
        self.db
            .run_transaction(move |conn| {
                Box::pin(async move {
                    let request = purchase_requests::table
                        .find(request_id)
                        .first::<PurchaseRequest>(conn)
                        .await
                        .map_err(|error| AppError::from_diesel(error, "PurchaseRequest"))?;

                    let requester_name = profiles::table
                        .filter(profiles::user_id.eq(request.created_by))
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
                        .filter(purchase_request_items::purchase_request_id.eq(request.id))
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
                        .map(|(id, name, unit)| (id, (name, unit)))
                        .collect();

                    let mut items: Vec<PurchaseRequestDetailItem> = request_items
                        .into_iter()
                        .map(|item| {
                            let product = products_by_id.get(&item.product_id);
                            PurchaseRequestDetailItem {
                                purchase_request_item_id: item.id,
                                product_id: item.product_id,
                                product_name: product
                                    .map(|(name, _)| name.clone())
                                    .unwrap_or_default(),
                                unit_of_measure: product.map(|(_, unit)| *unit).unwrap_or_default(),
                                requested_quantity: item.quantity,
                            }
                        })
                        .collect();
                    items.sort_by(|left, right| left.product_name.cmp(&right.product_name));

                    Ok(PurchaseRequestDetailResponse {
                        request,
                        requester_name,
                        items,
                    })
                })
            })
            .await
    }
}
