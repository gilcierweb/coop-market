use diesel::QueryResult;
use diesel::{ExpressionMethods, OptionalExtension, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::members as table;
use crate::models::member::{Member, NewMember};
pub use crate::repositories::traits::members_trait::IMemberRepository;

pub struct MembersRepository {
    db: DBPool,
}

impl MembersRepository {
    pub fn new(pool: DBPool) -> Self {
        Self { db: pool }
    }
}

#[async_trait::async_trait]
impl IMemberRepository for MembersRepository {
    async fn all(&self) -> QueryResult<Vec<Member>> {
        self.db
            .run(|conn| {
                Box::pin(async move {
                    table::table
                        .order(table::created_at.desc())
                        .load::<Member>(conn)
                        .await
                })
            })
            .await
    }

    async fn find(&self, id: &Uuid) -> QueryResult<Member> {
        let id = *id;
        self.db
            .run(move |conn| {
                Box::pin(async move { table::table.find(id).first::<Member>(conn).await })
            })
            .await
    }

    async fn find_by_user_id(&self, user_id: &Uuid) -> QueryResult<Option<Member>> {
        let user_id = *user_id;
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    table::table
                        .filter(table::user_id.eq(user_id))
                        .select(Member::as_select())
                        .first::<Member>(conn)
                        .await
                        .optional()
                })
            })
            .await
    }

    async fn create(&self, item: &NewMember) -> QueryResult<Member> {
        let item = item.clone();
        self.db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::insert_into(table::table)
                        .values(&item)
                        .returning(Member::as_returning())
                        .get_result(conn)
                        .await
                })
            })
            .await
    }
}

#[cfg(test)]
pub use crate::repositories::traits::members_trait::MockIMemberRepository;
