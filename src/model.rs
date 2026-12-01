use crate::{Result, Translatable, Translations, Value};
use serde::Serialize;

/// Model-owned JSON attributes and extension hooks for translations.
pub trait HasTranslations: laravel::model::Model + Serialize {
    /// Translatable columns or nested paths, such as `name` or `meta->description`.
    const TRANSLATABLE: &'static [&'static str];
    /// Additional declarations merged after [`Self::TRANSLATABLE`], without duplicates.
    const ADDITIONAL_TRANSLATABLE: &'static [&'static str] = &[];

    /// Return a declared model column's raw JSON value, without applying accessors.
    fn translation_attribute(&self, column: &str) -> Option<&Value>;

    /// Return a mutable JSON column, without applying mutators.
    ///
    /// # Errors
    /// Return [`crate::Error::UnknownColumn`] when the column is not exposed.
    fn translation_attribute_mut(&mut self, column: &str) -> Result<&mut Value>;

    /// Merge declarations in order, removing duplicates. Override for dynamic schemas.
    fn get_translatable_attributes(&self) -> Vec<&str> {
        let mut attributes = Vec::new();
        for attribute in Self::TRANSLATABLE
            .iter()
            .chain(Self::ADDITIONAL_TRANSLATABLE)
        {
            if !attributes.contains(attribute) {
                attributes.push(*attribute);
            }
        }
        attributes
    }

    /// Whether current-locale attribute reads may fall back. Defaults to `true`.
    fn use_fallback_locale(&self) -> bool {
        true
    }

    /// Override the package and application fallback locale for this model.
    fn get_fallback_locale(&self) -> Option<&str> {
        None
    }

    /// Transform a value before storage and event dispatch. Defaults to no change.
    ///
    /// # Errors
    /// Return an error to reject the value before the translation map is changed.
    fn mutate_translation(
        &mut self,
        _key: &str,
        _locale: &str,
        value: Value,
        _settings: &Translatable,
    ) -> Result<Value> {
        Ok(value)
    }

    /// Transform a value for presentation without changing storage.
    ///
    /// # Errors
    /// Return an error when the stored value cannot be presented.
    fn access_translation(&self, _key: &str, value: Value) -> Result<Value> {
        Ok(value)
    }

    /// Borrow this model with application- or request-owned settings.
    fn translations<'a>(&'a mut self, settings: &'a Translatable) -> Translations<'a, Self>
    where
        Self: Sized,
    {
        Translations::new(self, settings)
    }
}
