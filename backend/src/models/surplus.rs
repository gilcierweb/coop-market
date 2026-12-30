use diesel::{Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use time::{Date, OffsetDateTime};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::db::schema::surpluses;

crate::smallint_enum! {
    pub enum DistributionCriteria {
        TransactionVolume = 1 => "transaction_volume",
        CapitalShare = 2 => "capital_share",
    }
}

crate::smallint_enum! {
    pub enum SurplusStatus {
        Calculated = 1 => "calculated",
        ApprovedByAssembly = 2 => "approved_by_assembly",
        Distributed = 3 => "distributed",
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable, ToSchema)]
#[diesel(table_name = surpluses)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Surplus {
    #[serde(default)]
    pub id: Uuid,
    pub unit_id: Uuid,
    pub period_start: Date,
    pub period_end: Date,
    pub total_amount_cents: i64,
    pub distribution_criteria: DistributionCriteria,
    pub status: SurplusStatus,
    pub assembly_minutes_reference: Option<String>,
    pub approved_by: Option<Uuid>,
    #[serde(with = "crate::utils::wire_time::option")]
    pub approved_at: Option<OffsetDateTime>,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub updated_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, ToSchema)]
#[diesel(table_name = surpluses)]
pub struct NewSurplus {
    pub unit_id: Uuid,
    pub period_start: Date,
    pub period_end: Date,
    pub total_amount_cents: i64,
    pub distribution_criteria: DistributionCriteria,
    #[serde(default)]
    pub status: SurplusStatus,
    pub assembly_minutes_reference: Option<String>,
    pub approved_by: Option<Uuid>,
    #[serde(with = "crate::utils::wire_time::option")]
    pub approved_at: Option<OffsetDateTime>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_every_column_of_surpluses() {
        use diesel::prelude::*;
        let _select = surpluses::table.select(<Surplus as diesel::prelude::SelectableHelper<
            diesel::pg::Pg,
        >>::as_select());
    }

    #[test]
    fn surplus_enums_match_the_migration() {
        assert_eq!(DistributionCriteria::TransactionVolume.as_i16(), 1);
        assert_eq!(DistributionCriteria::CapitalShare.as_i16(), 2);
        assert_eq!(SurplusStatus::Calculated.as_i16(), 1);
        assert_eq!(SurplusStatus::ApprovedByAssembly.as_i16(), 2);
        assert_eq!(SurplusStatus::Distributed.as_i16(), 3);
    }
}
