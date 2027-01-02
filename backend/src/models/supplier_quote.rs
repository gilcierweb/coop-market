use diesel::{Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use time::{Date, OffsetDateTime};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::db::schema::supplier_quotes;

crate::smallint_enum! {
    pub enum SupplierQuoteStatus {
        Requested = 1 => "requested",
        Received = 2 => "received",
        Accepted = 3 => "accepted",
        Rejected = 4 => "rejected",
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable, ToSchema)]
#[diesel(table_name = supplier_quotes)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct SupplierQuote {
    #[serde(default)]
    pub id: Uuid,
    pub purchase_request_id: Uuid,
    pub supplier_id: Uuid,
    pub status: SupplierQuoteStatus,
    #[serde(with = "crate::utils::wire_time::date_option")]
    pub valid_until: Option<Date>,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub updated_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, ToSchema)]
#[diesel(table_name = supplier_quotes)]
pub struct NewSupplierQuote {
    pub purchase_request_id: Uuid,
    pub supplier_id: Uuid,
    #[serde(default)]
    pub status: SupplierQuoteStatus,
    #[serde(with = "crate::utils::wire_time::date_option")]
    pub valid_until: Option<Date>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_every_column_of_supplier_quotes() {
        use diesel::prelude::*;
        let _select =
            supplier_quotes::table.select(<SupplierQuote as diesel::prelude::SelectableHelper<
                diesel::pg::Pg,
            >>::as_select());
    }

    #[test]
    fn status_discriminants_match_the_migration() {
        assert_eq!(SupplierQuoteStatus::Requested.as_i16(), 1);
        assert_eq!(SupplierQuoteStatus::Accepted.as_i16(), 3);
        assert_eq!(SupplierQuoteStatus::Rejected.as_i16(), 4);
    }
}
