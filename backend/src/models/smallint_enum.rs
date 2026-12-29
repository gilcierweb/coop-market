//! Shared code generation for the 24 cooperative enums stored as PostgreSQL
//! SMALLINT discriminants. It emits the same Diesel `FromSql`/`ToSql` and
//! `from_i16`/`as_i16`/`label`/`parse`/`Display` shape as `ApiKeyScope`, so the
//! existing model is left untouched and the new enums avoid 24 copies of that
//! boilerplate. The Rust enum is the single source of truth: the database
//! holds only the integer, with no CHECK constraint or CREATE TYPE ENUM to
//! extend on deploy.

/// Declares a `smallint` enum with its Diesel SQL/serde/i18n-label plumbing.
/// Every variant must end with a comma; the first variant is the `Default`.
#[macro_export]
macro_rules! smallint_enum {
    (
        $(#[$meta:meta])*
        pub enum $name:ident {
            $(#[$first_meta:meta])* $first:ident = $first_value:expr => $first_label:literal,
            $($(#[$variant_meta:meta])* $variant:ident = $value:expr => $label:literal,)+
        }
    ) => {
        $(#[$meta])*
        #[repr(i16)]
        #[derive(
            Debug,
            Clone,
            Copy,
            PartialEq,
            Eq,
            Hash,
            Default,
            serde::Serialize,
            serde::Deserialize,
            diesel::FromSqlRow,
            diesel::AsExpression,
            utoipa::ToSchema,
        )]
        #[diesel(sql_type = diesel::sql_types::SmallInt)]
        pub enum $name {
            $(#[$first_meta])*
            #[default]
            $first = $first_value,
            $($(#[$variant_meta])* $variant = $value,)+
        }

        impl $name {
            pub fn from_i16(value: i16) -> Option<Self> {
                match value {
                    $first_value => Some(Self::$first),
                    $($value => Some(Self::$variant),)+
                    _ => None,
                }
            }

            pub fn as_i16(self) -> i16 {
                self as i16
            }

            pub fn label(self) -> &'static str {
                match self {
                    Self::$first => $first_label,
                    $(Self::$variant => $label,)+
                }
            }

            pub fn parse(value: &str) -> Option<Self> {
                let normalized = value.trim().to_ascii_lowercase();
                if normalized == $first_label {
                    return Some(Self::$first);
                }
                $(if normalized == $label {
                    return Some(Self::$variant);
                })+
                None
            }
        }

        impl diesel::deserialize::FromSql<diesel::sql_types::SmallInt, diesel::pg::Pg> for $name {
            fn from_sql(value: diesel::pg::PgValue<'_>) -> diesel::deserialize::Result<Self> {
                let discriminant = <i16 as diesel::deserialize::FromSql<
                    diesel::sql_types::SmallInt,
                    diesel::pg::Pg,
                >>::from_sql(value)?;
                Self::from_i16(discriminant).ok_or_else(|| {
                    format!("unknown {} discriminant {}", stringify!($name), discriminant).into()
                })
            }
        }

        impl diesel::serialize::ToSql<diesel::sql_types::SmallInt, diesel::pg::Pg> for $name {
            fn to_sql<'b>(
                &'b self,
                out: &mut diesel::serialize::Output<'b, '_, diesel::pg::Pg>,
            ) -> diesel::serialize::Result {
                use std::io::Write as _;
                out.write_all(&self.as_i16().to_be_bytes())
                    .map(|()| diesel::serialize::IsNull::No)
                    .map_err(|err| Box::new(err) as Box<_>)
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str(self.label())
            }
        }
    };
}

#[cfg(test)]
mod tests {
    crate::smallint_enum! {
        pub enum SampleStatus {
            Pending = 1 => "pending",
            Active = 2 => "active",
            Suspended = 4 => "suspended",
        }
    }

    #[test]
    fn maps_every_variant_to_its_own_discriminant() {
        assert_eq!(SampleStatus::Pending.as_i16(), 1);
        assert_eq!(SampleStatus::Active.as_i16(), 2);
        assert_eq!(SampleStatus::Suspended.as_i16(), 4);
        assert_eq!(SampleStatus::from_i16(1), Some(SampleStatus::Pending));
        assert_eq!(SampleStatus::from_i16(2), Some(SampleStatus::Active));
        assert_eq!(SampleStatus::from_i16(4), Some(SampleStatus::Suspended));
    }

    #[test]
    fn rejects_unknown_discriminants() {
        assert_eq!(SampleStatus::from_i16(0), None);
        assert_eq!(SampleStatus::from_i16(3), None);
        assert_eq!(SampleStatus::from_i16(-1), None);
    }

    #[test]
    fn parses_labels_case_insensitively_and_displays_them() {
        assert_eq!(SampleStatus::parse("Pending"), Some(SampleStatus::Pending));
        assert_eq!(SampleStatus::parse("  ACTIVE "), Some(SampleStatus::Active));
        assert_eq!(SampleStatus::parse("unknown"), None);
        assert_eq!(SampleStatus::Active.to_string(), "active");
    }

    #[test]
    fn defaults_to_the_first_variant() {
        assert_eq!(SampleStatus::default(), SampleStatus::Pending);
    }

    #[test]
    fn serializes_as_the_variant_name_and_round_trips() {
        let json = serde_json::to_string(&SampleStatus::Suspended).expect("serialize");
        assert_eq!(json, "\"Suspended\"");
        let decoded: SampleStatus = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(decoded, SampleStatus::Suspended);
    }
}
