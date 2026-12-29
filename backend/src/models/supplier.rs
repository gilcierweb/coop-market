use diesel::{Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use time::{OffsetDateTime};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::db::schema::suppliers;

crate::smallint_enum! {
    pub enum SupplierStatus {
        Active = 1 => "active",
        Inactive = 2 => "inactive",
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable, ToSchema)]
#[diesel(table_name = suppliers)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Supplier {
    #[serde(default)]
    pub id: Uuid,
    pub name: String,
    pub document: Option<String>,
    pub contact_email: Option<String>,
    pub contact_phone: Option<String>,
    pub status: SupplierStatus,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub updated_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, ToSchema)]
#[diesel(table_name = suppliers)]
pub struct NewSupplier {
    pub name: String,
    pub document: Option<String>,
    pub contact_email: Option<String>,
    pub contact_phone: Option<String>,
    #[serde(default)]
    pub status: SupplierStatus,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_every_column_of_suppliers() {
        use diesel::prelude::*;
        let _select = suppliers::table.select(
            <Supplier as diesel::prelude::SelectableHelper<diesel::pg::Pg>>::as_select()
        );
    }

    #[test]
    fn status_discriminants_match_the_migration() {
        assert_eq!(SupplierStatus::Active.as_i16(), 1);
        assert_eq!(SupplierStatus::Inactive.as_i16(), 2);
    }

}
