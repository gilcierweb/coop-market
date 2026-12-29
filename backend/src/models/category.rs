use diesel::{Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use time::{OffsetDateTime};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::db::schema::categories;

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable, ToSchema)]
#[diesel(table_name = categories)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Category {
    #[serde(default)]
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub updated_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, ToSchema)]
#[diesel(table_name = categories)]
pub struct NewCategory {
    pub slug: String,
    pub name: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_every_column_of_categories() {
        use diesel::prelude::*;
        let _select = categories::table.select(
            <Category as diesel::prelude::SelectableHelper<diesel::pg::Pg>>::as_select()
        );
    }

    #[test]
    fn new_category_omits_database_generated_fields() {
        let value = serde_json::to_value(NewCategory {
            slug: "staple_foods".to_string(),
            name: "Alimentos basicos".to_string(),
        })
        .expect("serialize");
        assert_eq!(value["slug"], "staple_foods");
        assert!(value.get("id").is_none());
        assert!(value.get("created_at").is_none());
    }

}
