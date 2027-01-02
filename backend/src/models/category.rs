use diesel::{Insertable, Queryable, Selectable};
use rust_i18n::t;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::db::schema::categories;
use crate::errors::{AppError, AppResult};

pub const CATEGORY_NAME_MAX_CHARS: usize = 255;
pub const CATEGORY_SLUG_MAX_CHARS: usize = 100;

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

/// Full-form update of a category. Categories carry no other columns.
#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct UpdateCategory {
    pub slug: String,
    pub name: String,
}

fn validate_name(name: &str) -> AppResult<()> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation(
            t!("admin.categories.validation.name_required").into_owned(),
        ));
    }
    if trimmed.chars().count() > CATEGORY_NAME_MAX_CHARS {
        return Err(AppError::Validation(
            t!("admin.categories.validation.name_too_long").into_owned(),
        ));
    }
    Ok(())
}

fn validate_slug(slug: &str) -> AppResult<()> {
    let trimmed = slug.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation(
            t!("admin.categories.validation.slug_required").into_owned(),
        ));
    }
    if trimmed.chars().count() > CATEGORY_SLUG_MAX_CHARS {
        return Err(AppError::Validation(
            t!("admin.categories.validation.slug_too_long").into_owned(),
        ));
    }
    // Lowercase ascii words separated by single hyphens: the shape URLs and
    // the unique index expect.
    let valid = trimmed.char_indices().all(|(index, character)| {
        character.is_ascii_lowercase()
            || character.is_ascii_digit()
            || (character == '-' && index > 0)
    }) && !trimmed.ends_with('-')
        && !trimmed.contains("--");
    if !valid {
        return Err(AppError::Validation(
            t!("admin.categories.validation.slug_invalid").into_owned(),
        ));
    }
    Ok(())
}

impl NewCategory {
    /// Trims the name and normalizes the slug to lowercase before persistence.
    /// The frontend generates hyphenated slugs; the backend validates the
    /// format instead of re-parameterizing (which would strip the hyphens).
    pub fn normalized(mut self) -> Self {
        self.name = self.name.trim().to_string();
        self.slug = self.slug.trim().to_lowercase();
        self
    }

    pub fn validate(&self) -> AppResult<()> {
        validate_name(&self.name)?;
        validate_slug(&self.slug)?;
        Ok(())
    }
}

impl UpdateCategory {
    pub fn normalized(mut self) -> Self {
        self.name = self.name.trim().to_string();
        self.slug = self.slug.trim().to_lowercase();
        self
    }

    pub fn validate(&self) -> AppResult<()> {
        validate_name(&self.name)?;
        validate_slug(&self.slug)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_every_column_of_categories() {
        use diesel::prelude::*;
        let _select = categories::table.select(<Category as diesel::prelude::SelectableHelper<
            diesel::pg::Pg,
        >>::as_select());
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

    #[test]
    fn accepts_a_valid_name_and_slug() {
        let category = NewCategory {
            name: "  Graos e Cereais  ".to_string(),
            slug: "graos-e-cereais".to_string(),
        }
        .normalized();
        assert!(category.validate().is_ok());
        assert_eq!(category.name, "Graos e Cereais");
    }

    #[test]
    fn rejects_blank_or_overlong_name() {
        let blank = NewCategory {
            name: "   ".to_string(),
            slug: "graos".to_string(),
        };
        assert!(blank.validate().is_err());

        let long = NewCategory {
            name: "a".repeat(CATEGORY_NAME_MAX_CHARS + 1),
            slug: "graos".to_string(),
        };
        assert!(long.validate().is_err());
    }

    #[test]
    fn rejects_an_invalid_slug_shape() {
        for slug in [
            "",
            "  ",
            "Uppercase",
            "trailing-",
            "double--hyphen",
            "espaço",
            "a b",
        ] {
            let category = NewCategory {
                name: "Categoria".to_string(),
                slug: slug.to_string(),
            };
            assert!(
                category.validate().is_err(),
                "slug {slug:?} must be invalid"
            );
        }
    }

    #[test]
    fn accepts_digits_and_hyphenated_words() {
        let category = NewCategory {
            name: "Nivel 2".to_string(),
            slug: "nivel-2".to_string(),
        };
        assert!(category.validate().is_ok());
    }

    #[test]
    fn update_shares_the_same_rules() {
        let valid = UpdateCategory {
            name: "Bebidas".to_string(),
            slug: "bebidas".to_string(),
        };
        assert!(valid.validate().is_ok());

        let invalid = UpdateCategory {
            name: "Bebidas".to_string(),
            slug: "Bebidas!".to_string(),
        };
        assert!(invalid.validate().is_err());
    }
}
