use actix_web::{HttpResponse, get, patch, post, web};
use rust_i18n::t;
use uuid::Uuid;

use crate::authz::ability::{AbilityAction, AbilityResource, CurrentAbility};
use crate::errors::{AppError, AppResult};
use crate::models::product::{NewProduct, Product, UpdateProduct};
use crate::repositories::container::AppContainer;
use crate::utils::pagination::{PaginatedResponse, PaginationParams};

fn map_db_error(error: diesel::result::Error, entity: &str) -> AppError {
    use diesel::result::DatabaseErrorKind;
    // The rules the database no longer enforce surface here: a missing
    // unit/category/supplier and a barcode another product already holds are
    // client errors, not server failures.
    if let diesel::result::Error::DatabaseError(DatabaseErrorKind::ForeignKeyViolation, _) = &error
    {
        return AppError::Validation(
            t!("admin.products.validation.reference_invalid").into_owned(),
        );
    }
    // shortcut: every unique violation maps to the barcode message; the
    // barcode index is the only non-primary unique constraint on products,
    // scope by constraint name when the next unique index lands.
    if let diesel::result::Error::DatabaseError(DatabaseErrorKind::UniqueViolation, _) = &error {
        return AppError::Conflict(t!("admin.products.validation.barcode_taken").into_owned());
    }
    match error {
        diesel::result::Error::NotFound => AppError::NotFound(entity.to_string()),
        other => AppError::Database(other),
    }
}

#[utoipa::path(get, path = "/api/v1/admin/units/{unit_id}/products", tag = "products", params(("unit_id" = Uuid, Path, description = "Parent identifier")), responses((status = 200, description = "List of Product", body = Vec<Product>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/units/{unit_id}/products")]
pub async fn list_products_by_unit(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    unit_id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Products)?;
    let items = container
        .products
        .list_by_unit_id(&unit_id.into_inner())
        .await
        .map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(items))
}

/// Active products whose cached stock is below their minimum threshold.
/// The route is static and must be registered before `/{id}` so actix does
/// not parse "low-stock" as a product UUID.
#[utoipa::path(get, path = "/api/v1/admin/products/low-stock", tag = "products", responses((status = 200, description = "Products below minimum stock", body = Vec<Product>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/products/low-stock")]
pub async fn list_low_stock_products(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Products)?;
    let items = container.inventory.low_stock_products(None).await?;
    Ok(HttpResponse::Ok().json(items))
}

#[utoipa::path(get, path = "/api/v1/admin/products/{id}", tag = "products", params(("id" = Uuid, Path, description = "Resource identifier")), responses((status = 200, description = "Product found", body = Product), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority"), (status = 404, description = "Product not found")), security(("bearer_auth" = [])))]
#[get("/products/{id}")]
pub async fn find_product(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    id: web::Path<Uuid>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Products)?;
    let item = container
        .products
        .find(&id.into_inner())
        .await
        .map_err(|e| map_db_error(e, "Product"))?;
    Ok(HttpResponse::Ok().json(item))
}

#[utoipa::path(post, path = "/api/v1/admin/products", tag = "products", request_body = NewProduct, responses((status = 201, description = "Product created", body = Product), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority"), (status = 409, description = "Barcode already registered"), (status = 422, description = "Validation error")), security(("bearer_auth" = [])))]
#[post("/products")]
pub async fn create_product(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    body: web::Json<NewProduct>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Create, AbilityResource::Products)?;
    let new_product = body.into_inner();
    new_product.validate()?;
    let created = container
        .products
        .create(&new_product)
        .await
        .map_err(|error| map_db_error(error, "Product"))?;
    Ok(HttpResponse::Created().json(created))
}

#[utoipa::path(patch, path = "/api/v1/admin/products/{id}", tag = "products", params(("id" = Uuid, Path, description = "Product identifier")), request_body = UpdateProduct, responses((status = 200, description = "Product updated", body = Product), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority"), (status = 404, description = "Product not found"), (status = 409, description = "Barcode already registered"), (status = 422, description = "Validation error")), security(("bearer_auth" = [])))]
#[patch("/products/{id}")]
pub async fn update_product(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    id: web::Path<Uuid>,
    body: web::Json<UpdateProduct>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Update, AbilityResource::Products)?;
    let update = body.into_inner().normalized();
    update.validate()?;
    let updated = container
        .products
        .update(&id.into_inner(), &update)
        .await
        .map_err(|error| map_db_error(error, "Product"))?;
    Ok(HttpResponse::Ok().json(updated))
}

#[utoipa::path(get, path = "/api/v1/admin/products", tag = "products", params(("page" = Option<i64>, Query, description = "Page number (1-based)"), ("per_page" = Option<i64>, Query, description = "Items per page")), responses((status = 200, description = "Paginated list of Product", body = PaginatedResponse<Product>), (status = 401, description = "Authentication required"), (status = 403, description = "Missing authority")), security(("bearer_auth" = [])))]
#[get("/products")]
pub async fn list_products(
    ability: CurrentAbility,
    container: web::Data<AppContainer>,
    pagination: web::Query<PaginationParams>,
) -> AppResult<HttpResponse> {
    ability.authorize(AbilityAction::Read, AbilityResource::Products)?;
    let params = pagination.into_inner().validated();
    let items = container.products.all().await.map_err(AppError::Database)?;
    let total = items.len() as i64;
    let data = items
        .into_iter()
        .skip(params.offset() as usize)
        .take(params.limit() as usize)
        .collect();
    Ok(HttpResponse::Ok().json(PaginatedResponse::new(
        data,
        total,
        params.page,
        params.per_page,
    )))
}
pub fn config(cfg: &mut web::ServiceConfig) {
    // Static routes before the dynamic `/{id}` route.
    cfg.service(list_low_stock_products);
    cfg.service(list_products);
    cfg.service(list_products_by_unit);
    cfg.service(find_product);
    cfg.service(create_product);
    cfg.service(update_product);
}

#[cfg(test)]
mod tests {
    use super::*;
    use diesel::result::DatabaseErrorKind;

    // diesel implements DatabaseErrorInformation for String, so the test can
    // build the exact database error shape without a database.
    fn database_error(kind: DatabaseErrorKind) -> diesel::result::Error {
        diesel::result::Error::DatabaseError(kind, Box::new("fake database error".to_string()))
    }

    #[test]
    fn maps_foreign_key_violations_to_a_readable_validation_error() {
        let error = map_db_error(
            database_error(DatabaseErrorKind::ForeignKeyViolation),
            "Product",
        );
        assert!(matches!(error, AppError::Validation(_)));
    }

    #[test]
    fn maps_unique_violations_to_a_conflict() {
        let error = map_db_error(
            database_error(DatabaseErrorKind::UniqueViolation),
            "Product",
        );
        assert!(matches!(error, AppError::Conflict(_)));
    }

    #[test]
    fn keeps_other_database_failures_as_server_errors() {
        let error = map_db_error(
            database_error(DatabaseErrorKind::NotNullViolation),
            "Product",
        );
        assert!(matches!(error, AppError::Database(_)));
    }
}
