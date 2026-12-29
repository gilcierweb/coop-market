use diesel::{Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use time::{OffsetDateTime};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::db::schema::units;

crate::smallint_enum! {
    pub enum UnitStatus {
        Active = 1 => "active",
        Inactive = 2 => "inactive",
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable, ToSchema)]
#[diesel(table_name = units)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Unit {
    #[serde(default)]
    pub id: Uuid,
    pub name: String,
    pub city: String,
    pub state: String,
    pub status: UnitStatus,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub updated_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, ToSchema)]
#[diesel(table_name = units)]
pub struct NewUnit {
    pub name: String,
    pub city: String,
    pub state: String,
    #[serde(default)]
    pub status: UnitStatus,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_every_column_of_units() {
        use diesel::prelude::*;
        let _select = units::table.select(
            <Unit as diesel::prelude::SelectableHelper<diesel::pg::Pg>>::as_select()
        );
    }

    #[test]
    fn status_defaults_to_active_and_maps_to_smallint() {
        assert_eq!(UnitStatus::default(), UnitStatus::Active);
        assert_eq!(UnitStatus::Active.as_i16(), 1);
        assert_eq!(UnitStatus::from_i16(2), Some(UnitStatus::Inactive));
        assert_eq!(UnitStatus::parse("inactive"), Some(UnitStatus::Inactive));
    }

}
