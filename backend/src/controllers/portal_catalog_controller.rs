//! Public portal catalog read endpoints.
//!
//! These routes live inside `/api/v1`, so the application API key and the rate
//! limiter still apply, but they carry no JWT: visitors browse the catalog
//! before registering. The member-only order and credit endpoints arrive in a
//! later slice. Every response is a read projection that hides internal
//! columns such as supplier, minimum stock and exact stock quantity.

use actix_web::{HttpResponse, get, web};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::models::product::{Product, ProductStatus, UnitOfMeasure};
use crate::models::unit::{Unit, UnitStatus};
use crate::repositories::container::AppContainer;
use crate::utils::pagination::{DEFAULT_PAGE_SIZE, PaginatedResponse, PaginationParams};

/// Query string of the public product list. Pagination fields are explicit
/// (not a flattened `PaginationParams`) because `serde_urlencoded`, which
/// powers `web::Query`, does not reliably support `flatten`.
#[derive(Debug, Deserialize)]
pub struct CatalogProductListQuery {
    pub unit_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub search: Option<String>,
    #[serde(default = "default_page")]
    pub page: i64,
    #[serde(default = "default_per_page")]
    pub per_page: i64,
}

fn default_page() -> i64 {
    1
}

fn default_per_page() -> i64 {
    DEFAULT_PAGE_SIZE
}

/// Safe product projection for the public catalog. The internal columns stay
/// in the domain model and never reach the wire.
#[derive(Debug, Serialize, ToSchema)]
pub struct CatalogProductDto {
    pub id: Uuid,
    pub unit_id: Uuid,
    pub category_id: Uuid,
    pub name: String,
    pub unit_of_measure: UnitOfMeasure,
    pub market_price_cents: i64,
    pub member_price_cents: i64,
    pub discount_percent: i16,
    /// Derived availability instead of the exact stock count.
    pub available: bool,
}

impl From<Product> for CatalogProductDto {
    fn from(product: Product) -> Self {
        // Computed before the fields below move out of the product.
        let member_price_cents = product.member_price_cents();
        Self {
            id: product.id,
            unit_id: product.unit_id,
            category_id: product.category_id,
            name: product.name,
            unit_of_measure: product.unit_of_measure,
            market_price_cents: product.market_price_cents,
            member_price_cents,
            discount_percent: product.discount_percent,
            available: product.stock_quantity > 0,
        }
    }
}

/// Paginated catalog page carrying the unit the server resolved, so the
/// client can reflect the default in its unit selector without a second
/// request or guessing the oldest unit.
#[derive(Debug, Serialize, ToSchema)]
pub struct CatalogProductListResponse {
    pub data: Vec<CatalogProductDto>,
    pub pagination: crate::utils::pagination::PaginationMeta,
    pub unit_id: Option<Uuid>,
}

/// Picks the unit a visitor browses when no `unit_id` is supplied.
///
/// Units are regional and few, so the list is already loaded by the caller.
/// The oldest active unit is the deterministic default that matches the first
/// operating unit (Fortaleza). When the platform runs several active units,
/// the frontend renders a selector and always sends `unit_id`; revisit this
/// default in the multi-unit phase.
fn default_unit_id(units: &[Unit]) -> Option<Uuid> {
    // `created_at` can tie for units seeded in one transaction, so break ties
    // by id to keep the default stable across requests and list ordering.
    units
        .iter()
        .filter(|unit| unit.status == UnitStatus::Active)
        .min_by(|a, b| {
            a.created_at
                .cmp(&b.created_at)
                .then_with(|| a.id.cmp(&b.id))
        })
        .map(|unit| unit.id)
}

#[utoipa::path(
    get,
    path = "/api/v1/portal/catalog/units",
    tag = "portal_catalog",
    responses((status = 200, description = "Active units", body = Vec<Unit>))
)]
#[get("/portal/catalog/units")]
pub async fn list_units(container: web::Data<AppContainer>) -> AppResult<HttpResponse> {
    let units = container.units.all().await.map_err(AppError::Database)?;
    let active_units: Vec<Unit> = units
        .into_iter()
        .filter(|unit| unit.status == UnitStatus::Active)
        .collect();
    Ok(HttpResponse::Ok().json(active_units))
}

#[utoipa::path(
    get,
    path = "/api/v1/portal/catalog/categories",
    tag = "portal_catalog",
    responses((status = 200, description = "Categories", body = Vec<crate::models::category::Category>))
)]
#[get("/portal/catalog/categories")]
pub async fn list_categories(container: web::Data<AppContainer>) -> AppResult<HttpResponse> {
    let categories = container
        .categories
        .all()
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(categories))
}

#[utoipa::path(
    get,
    path = "/api/v1/portal/catalog/products",
    tag = "portal_catalog",
    responses((status = 200, description = "Paginated active products", body = CatalogProductListResponse))
)]
#[get("/portal/catalog/products")]
pub async fn list_products(
    container: web::Data<AppContainer>,
    query: web::Query<CatalogProductListQuery>,
) -> AppResult<HttpResponse> {
    let query = query.into_inner();
    let pagination = PaginationParams::new(query.page, query.per_page);

    // Resolve the browsed unit. An explicit id must reference an active unit:
    // an inactive or missing unit is invisible to visitors and answers 404,
    // matching the units list. Without an explicit id the oldest active unit
    // is the deterministic default; with no active unit the catalog is empty.
    let unit_id = match query.unit_id {
        Some(requested_unit_id) => {
            let unit = container
                .units
                .find(&requested_unit_id)
                .await
                .map_err(|error| AppError::from_diesel(error, "Unit"))?;
            if unit.status != UnitStatus::Active {
                return Err(AppError::NotFound("Unit".to_string()));
            }
            Some(unit.id)
        },
        None => {
            let units = container.units.all().await.map_err(AppError::Database)?;
            default_unit_id(&units)
        },
    };

    let (products, total) = match unit_id {
        Some(resolved_unit_id) => container
            .products
            .search_catalog(
                Some(resolved_unit_id),
                query.category_id,
                query.search,
                pagination.limit(),
                pagination.offset(),
            )
            .await
            .map_err(AppError::Database)?,
        None => (Vec::new(), 0),
    };

    let data: Vec<CatalogProductDto> = products.into_iter().map(Into::into).collect();
    let paginated = PaginatedResponse::new(data, total, pagination.page, pagination.per_page);
    Ok(HttpResponse::Ok().json(CatalogProductListResponse {
        data: paginated.data,
        pagination: paginated.pagination,
        unit_id,
    }))
}

#[utoipa::path(
    get,
    path = "/api/v1/portal/catalog/products/{id}",
    tag = "portal_catalog",
    params(("id" = Uuid, Path, description = "Product identifier")),
    responses(
        (status = 200, description = "Active product", body = CatalogProductDto),
        (status = 404, description = "Product not found or inactive")
    )
)]
#[get("/portal/catalog/products/{id}")]
pub async fn find_product(
    container: web::Data<AppContainer>,
    id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    let product = container
        .products
        .find(&id.into_inner())
        .await
        .map_err(|error| AppError::from_diesel(error, "Product"))?;

    // An inactive product is invisible to visitors, not a distinguishable
    // state, so it answers 404 like a missing id. The same applies when its
    // unit was deactivated after the product was created.
    if product.status != ProductStatus::Active {
        return Err(AppError::NotFound("Product".to_string()));
    }
    let unit = container
        .units
        .find(&product.unit_id)
        .await
        .map_err(|error| AppError::from_diesel(error, "Unit"))?;
    if unit.status != UnitStatus::Active {
        return Err(AppError::NotFound("Product".to_string()));
    }

    Ok(HttpResponse::Ok().json(CatalogProductDto::from(product)))
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(list_units);
    cfg.service(list_categories);
    cfg.service(list_products);
    cfg.service(find_product);
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::OffsetDateTime;

    fn unit_with(id: Uuid, status: UnitStatus, created_at: OffsetDateTime) -> Unit {
        Unit {
            id,
            name: "Unidade Teste".to_string(),
            city: "Fortaleza".to_string(),
            state: "CE".to_string(),
            status,
            created_at,
            updated_at: created_at,
        }
    }

    #[test]
    fn default_unit_picks_the_oldest_active_unit() {
        let oldest = Uuid::new_v4();
        let newest = Uuid::new_v4();
        let inactive = Uuid::new_v4();
        let now = OffsetDateTime::now_utc();

        let units = vec![
            unit_with(newest, UnitStatus::Active, now),
            unit_with(oldest, UnitStatus::Active, now - time::Duration::days(30)),
            unit_with(
                inactive,
                UnitStatus::Inactive,
                now - time::Duration::days(60),
            ),
        ];

        assert_eq!(default_unit_id(&units), Some(oldest));
    }

    #[test]
    fn default_unit_breaks_equal_timestamps_by_id() {
        let lower_id = Uuid::from_u128(10);
        let higher_id = Uuid::from_u128(20);
        let now = OffsetDateTime::now_utc();
        let units = vec![
            unit_with(higher_id, UnitStatus::Active, now),
            unit_with(lower_id, UnitStatus::Active, now),
        ];

        assert_eq!(default_unit_id(&units), Some(lower_id.min(higher_id)));
    }

    #[test]
    fn default_unit_is_none_without_an_active_unit() {
        let now = OffsetDateTime::now_utc();
        let units = vec![unit_with(Uuid::new_v4(), UnitStatus::Inactive, now)];
        assert_eq!(default_unit_id(&units), None);
    }

    #[test]
    fn product_dto_hides_internal_columns_and_derives_availability() {
        let product = Product {
            id: Uuid::new_v4(),
            unit_id: Uuid::new_v4(),
            category_id: Uuid::new_v4(),
            supplier_id: Some(Uuid::new_v4()),
            name: "Arroz".to_string(),
            description: None,
            unit_of_measure: UnitOfMeasure::Kg,
            market_price_cents: 1000,
            cost_price_cents: None,
            discount_percent: 20,
            barcode: None,
            brand: None,
            expires_on: None,
            stock_quantity: 0,
            min_stock_quantity: 5,
            status: ProductStatus::Active,
            created_at: OffsetDateTime::now_utc(),
            updated_at: OffsetDateTime::now_utc(),
        };

        let dto = CatalogProductDto::from(product);
        assert!(!dto.available);
        let json = serde_json::to_value(&dto).expect("dto serializes");
        assert!(json.get("supplier_id").is_none());
        assert!(json.get("min_stock_quantity").is_none());
        assert!(json.get("stock_quantity").is_none());
        assert_eq!(json["member_price_cents"], 800);
    }
}
