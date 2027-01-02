use diesel::QueryResult;
use diesel::{ExpressionMethods, PgTextExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::products as table;
use crate::models::product::{NewProduct, Product, ProductStatus, UpdateProduct};
pub use crate::repositories::traits::products_trait::IProductRepository;

pub struct ProductsRepository {
    db: DBPool,
}

impl ProductsRepository {
    pub fn new(pool: DBPool) -> Self {
        Self { db: pool }
    }
}

#[async_trait::async_trait]
impl IProductRepository for ProductsRepository {
    async fn all(&self) -> QueryResult<Vec<Product>> {
        self.db
            .run(|conn| {
                Box::pin(async move {
                    table::table
                        .order(table::created_at.desc())
                        .load::<Product>(conn)
                        .await
                })
            })
            .await
    }

    async fn find(&self, id: &Uuid) -> QueryResult<Product> {
        let id = *id;
        self.db
            .run(move |conn| {
                Box::pin(async move { table::table.find(id).first::<Product>(conn).await })
            })
            .await
    }

    async fn list_by_unit_id(&self, unit_id: &Uuid) -> QueryResult<Vec<Product>> {
        let unit_id = *unit_id;
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    table::table
                        .filter(table::unit_id.eq(unit_id))
                        .order(table::name.asc())
                        .load::<Product>(conn)
                        .await
                })
            })
            .await
    }

    async fn search_catalog(
        &self,
        unit_id: Option<Uuid>,
        category_id: Option<Uuid>,
        search: Option<String>,
        limit: i64,
        offset: i64,
    ) -> QueryResult<(Vec<Product>, i64)> {
        let active_status = ProductStatus::Active.as_i16();
        // Cap the term length and escape LIKE metacharacters so a visitor
        // searching for "100%" matches the literal text instead of every row.
        let search_term = search
            .map(|term| term.trim().chars().take(100).collect::<String>())
            .filter(|term| !term.is_empty())
            .map(|term| escape_like_pattern(&term));

        self.db
            .run(move |conn| {
                Box::pin(async move {
                    // A fresh boxed query per execution: count and page cannot
                    // share one consumed statement. The filters are identical,
                    // so the pagination metadata describes the page rows.
                    let filtered = || {
                        let mut query = table::table
                            .into_boxed()
                            .filter(table::status.eq(active_status));

                        if let Some(unit) = unit_id {
                            query = query.filter(table::unit_id.eq(unit));
                        }
                        if let Some(category) = category_id {
                            query = query.filter(table::category_id.eq(category));
                        }
                        if let Some(term) = search_term.as_deref() {
                            query = query.filter(table::name.ilike(format!("%{term}%")));
                        }
                        query
                    };

                    let total: i64 = filtered().count().get_result(conn).await?;
                    let items = filtered()
                        .order(table::name.asc())
                        .limit(limit)
                        .offset(offset)
                        .load::<Product>(conn)
                        .await?;

                    Ok((items, total))
                })
            })
            .await
    }

    async fn create(&self, item: &NewProduct) -> QueryResult<Product> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(table::table)
                        .values(&item)
                        .returning(Product::as_returning())
                        .get_result(conn)
                        .await
                })
            })
            .await
    }

    async fn update(&self, id: &Uuid, item: &UpdateProduct) -> QueryResult<Product> {
        let id = *id;
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::update(table::table.find(id))
                        .set((
                            table::unit_id.eq(item.unit_id),
                            table::category_id.eq(item.category_id),
                            table::supplier_id.eq(item.supplier_id),
                            table::name.eq(item.name),
                            table::description.eq(item.description),
                            table::unit_of_measure.eq(item.unit_of_measure),
                            table::market_price_cents.eq(item.market_price_cents),
                            table::cost_price_cents.eq(item.cost_price_cents),
                            table::discount_percent.eq(item.discount_percent),
                            table::barcode.eq(item.barcode),
                            table::brand.eq(item.brand),
                            table::expires_on.eq(item.expires_on),
                            table::min_stock_quantity.eq(item.min_stock_quantity),
                            table::status.eq(item.status),
                            table::updated_at.eq(time::OffsetDateTime::now_utc()),
                        ))
                        .returning(Product::as_returning())
                        .get_result(conn)
                        .await
                })
            })
            .await
    }
}

/// Escapes `%`, `_` and the escape character itself so an ILIKE pattern
/// matches user input literally. PostgreSQL's default LIKE escape is `\`.
pub(crate) fn escape_like_pattern(term: &str) -> String {
    let mut escaped = String::with_capacity(term.len());
    for character in term.chars() {
        if matches!(character, '\\' | '%' | '_') {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    escaped
}

#[cfg(test)]
pub use crate::repositories::traits::products_trait::MockIProductRepository;

#[cfg(test)]
mod like_pattern_tests {
    use super::escape_like_pattern;

    #[test]
    fn escapes_wildcards_and_backslash_but_keeps_plain_text() {
        assert_eq!(escape_like_pattern("arroz"), "arroz");
        assert_eq!(
            escape_like_pattern("100%_off\\sale"),
            "100\\%\\_off\\\\sale"
        );
    }
}
