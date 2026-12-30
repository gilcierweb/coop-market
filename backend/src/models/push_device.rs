use diesel::{Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::db::schema::push_devices;

crate::smallint_enum! {
    pub enum PushPlatform {
        Android = 1 => "android",
        Ios = 2 => "ios",
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable, ToSchema)]
#[diesel(table_name = push_devices)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct PushDevice {
    #[serde(default)]
    pub id: Uuid,
    pub user_id: Uuid,
    pub platform: PushPlatform,
    pub push_token: String,
    #[serde(with = "crate::utils::wire_time::option")]
    pub last_seen_at: Option<OffsetDateTime>,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, ToSchema)]
#[diesel(table_name = push_devices)]
pub struct NewPushDevice {
    pub user_id: Uuid,
    pub platform: PushPlatform,
    pub push_token: String,
    #[serde(with = "crate::utils::wire_time::option")]
    pub last_seen_at: Option<OffsetDateTime>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_every_column_of_push_devices() {
        use diesel::prelude::*;
        let _select =
            push_devices::table.select(<PushDevice as diesel::prelude::SelectableHelper<
                diesel::pg::Pg,
            >>::as_select());
    }

    #[test]
    fn platform_discriminants_match_the_migration() {
        assert_eq!(PushPlatform::Android.as_i16(), 1);
        assert_eq!(PushPlatform::Ios.as_i16(), 2);
        assert_eq!(PushPlatform::parse("ios"), Some(PushPlatform::Ios));
    }
}
