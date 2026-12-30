use diesel::{Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::db::schema::oauth_identities;

crate::smallint_enum! {
    pub enum OAuthProvider {
        Google = 1 => "google",
        Apple = 2 => "apple",
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable, ToSchema)]
#[diesel(table_name = oauth_identities)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct OAuthIdentity {
    #[serde(default)]
    pub id: Uuid,
    pub user_id: Uuid,
    pub provider: OAuthProvider,
    pub provider_user_id: String,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, ToSchema)]
#[diesel(table_name = oauth_identities)]
pub struct NewOAuthIdentity {
    pub user_id: Uuid,
    pub provider: OAuthProvider,
    pub provider_user_id: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_every_column_of_oauth_identities() {
        use diesel::prelude::*;
        let _select =
            oauth_identities::table.select(<OAuthIdentity as diesel::prelude::SelectableHelper<
                diesel::pg::Pg,
            >>::as_select());
    }

    #[test]
    fn provider_discriminants_match_the_migration() {
        assert_eq!(OAuthProvider::Google.as_i16(), 1);
        assert_eq!(OAuthProvider::Apple.as_i16(), 2);
        assert_eq!(OAuthProvider::parse("google"), Some(OAuthProvider::Google));
    }
}
