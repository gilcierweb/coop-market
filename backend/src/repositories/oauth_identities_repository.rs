use diesel::QueryResult;
use diesel::{
    BoolExpressionMethods, ExpressionMethods, OptionalExtension, QueryDsl, SelectableHelper,
};
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::oauth_identities as table;
use crate::models::oauth_identity::{NewOAuthIdentity, OAuthIdentity, OAuthProvider};
pub use crate::repositories::traits::oauth_identities_trait::IOAuthIdentityRepository;

pub struct OAuthIdentitiesRepository {
    db: DBPool,
}

impl OAuthIdentitiesRepository {
    pub fn new(pool: DBPool) -> Self {
        Self { db: pool }
    }
}

#[async_trait::async_trait]
impl IOAuthIdentityRepository for OAuthIdentitiesRepository {
    async fn all(&self) -> QueryResult<Vec<OAuthIdentity>> {
        self.db
            .run(|conn| {
                Box::pin(async move {
                    table::table
                        .order(table::created_at.desc())
                        .load::<OAuthIdentity>(conn)
                        .await
                })
            })
            .await
    }

    async fn find(&self, id: &Uuid) -> QueryResult<OAuthIdentity> {
        let id = *id;
        self.db
            .run(move |conn| {
                Box::pin(async move { table::table.find(id).first::<OAuthIdentity>(conn).await })
            })
            .await
    }

    async fn list_by_user_id(&self, user_id: &Uuid) -> QueryResult<Vec<OAuthIdentity>> {
        let user_id = *user_id;
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    table::table
                        .filter(table::user_id.eq(user_id))
                        .order(table::created_at.desc())
                        .load::<OAuthIdentity>(conn)
                        .await
                })
            })
            .await
    }

    async fn find_by_provider_subject(
        &self,
        provider: &OAuthProvider,
        provider_user_id: &str,
    ) -> QueryResult<Option<OAuthIdentity>> {
        let provider = *provider;
        let provider_user_id = provider_user_id.to_string();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    table::table
                        .filter(
                            table::provider
                                .eq(provider)
                                .and(table::provider_user_id.eq(provider_user_id)),
                        )
                        .select(OAuthIdentity::as_select())
                        .first::<OAuthIdentity>(conn)
                        .await
                        .optional()
                })
            })
            .await
    }

    async fn create(&self, item: &NewOAuthIdentity) -> QueryResult<OAuthIdentity> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(table::table)
                        .values(&item)
                        .returning(OAuthIdentity::as_returning())
                        .get_result(conn)
                        .await
                })
            })
            .await
    }
}

#[cfg(test)]
pub use crate::repositories::traits::oauth_identities_trait::MockIOAuthIdentityRepository;
