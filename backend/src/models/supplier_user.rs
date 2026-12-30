use diesel::{Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::db::schema::supplier_users;

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable, ToSchema)]
#[diesel(table_name = supplier_users)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct SupplierUser {
    pub user_id: Uuid,
    pub supplier_id: Uuid,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, ToSchema)]
#[diesel(table_name = supplier_users)]
pub struct NewSupplierUser {
    pub user_id: Uuid,
    pub supplier_id: Uuid,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_every_column_of_supplier_users() {
        use diesel::prelude::*;
        let _select =
            supplier_users::table.select(<SupplierUser as diesel::prelude::SelectableHelper<
                diesel::pg::Pg,
            >>::as_select());
    }

    #[test]
    fn link_carries_only_the_two_identifiers() {
        let value = serde_json::to_value(NewSupplierUser {
            user_id: Uuid::new_v4(),
            supplier_id: Uuid::new_v4(),
        })
        .expect("serialize");
        assert!(value.get("user_id").is_some());
        assert!(value.get("supplier_id").is_some());
        assert!(value.get("created_at").is_none());
    }
}
