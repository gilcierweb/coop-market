use diesel::{Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::db::schema::surplus_distributions;

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable, ToSchema)]
#[diesel(table_name = surplus_distributions)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct SurplusDistribution {
    #[serde(default)]
    pub id: Uuid,
    pub surplus_id: Uuid,
    pub member_id: Uuid,
    pub amount_cents: i64,
    #[serde(with = "crate::utils::wire_time::option")]
    pub paid_at: Option<OffsetDateTime>,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, ToSchema)]
#[diesel(table_name = surplus_distributions)]
pub struct NewSurplusDistribution {
    pub surplus_id: Uuid,
    pub member_id: Uuid,
    pub amount_cents: i64,
    #[serde(with = "crate::utils::wire_time::option")]
    pub paid_at: Option<OffsetDateTime>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_every_column_of_surplus_distributions() {
        use diesel::prelude::*;
        let _select =
            surplus_distributions::table
                .select(<SurplusDistribution as diesel::prelude::SelectableHelper<
                diesel::pg::Pg,
            >>::as_select());
    }

    #[test]
    fn distribution_keeps_the_payment_timestamp_optional() {
        let value = serde_json::to_value(NewSurplusDistribution {
            surplus_id: Uuid::new_v4(),
            member_id: Uuid::new_v4(),
            amount_cents: 1500,
            paid_at: None,
        })
        .expect("serialize");
        assert!(value["paid_at"].is_null());
        assert!(value.get("created_at").is_none());
    }
}
