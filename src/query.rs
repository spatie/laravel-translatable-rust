use crate::Translatable;
use laravel::db::{self, Builder, IntoExpr, col};

/// Operators supported by translation scopes. Values use the framework's typed bindings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Comparison {
    /// Exact equality.
    Equal,
    /// Inequality.
    NotEqual,
    /// Strictly less than.
    Less,
    /// Less than or equal.
    LessOrEqual,
    /// Strictly greater than.
    Greater,
    /// Greater than or equal.
    GreaterOrEqual,
    /// Case-sensitive SQL LIKE.
    Like,
    /// The database's ordinary LIKE, case-insensitive for ASCII on SQLite.
    LikeInsensitive,
}

/// Translation scopes on the real framework's model and table query builders.
pub trait TranslationQuery: Sized {
    /// Require a non-null raw JSON value for this locale.
    fn where_locale(self, column: &str, locale: &str) -> Self;
    /// Require any of these locales in one OR group. An empty list matches no rows.
    fn where_locales(self, column: &str, locales: &[&str]) -> Self;
    /// Compare a locale's raw value using a bound SQL expression.
    fn where_json_contains_locale(
        self,
        column: &str,
        locale: &str,
        value: impl IntoExpr,
        comparison: Comparison,
    ) -> Self;
    /// Compare any supplied locale in one OR group. An empty list matches no rows.
    fn where_json_contains_locales(
        self,
        column: &str,
        locales: &[&str],
        value: impl IntoExpr,
        comparison: Comparison,
    ) -> Self;
    /// Search any column/locale pair with `%search%`, preserving SQL LIKE wildcards.
    ///
    /// Omitted locales use the settings' search locales, or the current locale.
    /// Empty columns or explicit empty locales match no rows. Column and locale
    /// identifiers follow the framework's JSON path grammar; use approved language tags.
    fn where_translation_like(
        self,
        columns: &[&str],
        search: &str,
        locales: Option<&[&str]>,
        settings: &Translatable,
    ) -> Self;
}

impl<M> TranslationQuery for Builder<M> {
    fn where_locale(self, column: &str, locale: &str) -> Self {
        self.where_locales(column, &[locale])
    }

    fn where_locales(self, column: &str, locales: &[&str]) -> Self {
        self.filter(db::any(
            locales
                .iter()
                .map(|locale| col(format!("{column}->{locale}")).is_not_null()),
        ))
    }

    fn where_json_contains_locale(
        self,
        column: &str,
        locale: &str,
        value: impl IntoExpr,
        comparison: Comparison,
    ) -> Self {
        self.where_json_contains_locales(column, &[locale], value, comparison)
    }

    fn where_json_contains_locales(
        self,
        column: &str,
        locales: &[&str],
        value: impl IntoExpr,
        comparison: Comparison,
    ) -> Self {
        let value = value.into_expr();
        self.filter(db::any(locales.iter().map(|locale| {
            let field = col(format!("{column}->{locale}"));
            let value = value.clone();
            match comparison {
                Comparison::Equal => field.eq(value),
                Comparison::NotEqual => field.ne(value),
                Comparison::Less => field.lt(value),
                Comparison::LessOrEqual => field.le(value),
                Comparison::Greater => field.gt(value),
                Comparison::GreaterOrEqual => field.ge(value),
                Comparison::Like => field.like_case_sensitive(value),
                Comparison::LikeInsensitive => field.like(value),
            }
        })))
    }

    fn where_translation_like(
        self,
        columns: &[&str],
        search: &str,
        locales: Option<&[&str]>,
        settings: &Translatable,
    ) -> Self {
        let defaults;
        let locales = if let Some(locales) = locales {
            locales
        } else {
            defaults = if settings.locales.is_empty() {
                vec![settings.locale.as_str()]
            } else {
                settings.locales.iter().map(String::as_str).collect()
            };
            &defaults
        };
        self.filter(db::any(columns.iter().flat_map(|column| {
            locales
                .iter()
                .map(move |locale| col(format!("{column}->{locale}")).like(format!("%{search}%")))
        })))
    }
}
