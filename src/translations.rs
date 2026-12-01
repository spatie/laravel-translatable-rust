use crate::{
    Attributes, Error, HasTranslations, Map, MissingTranslation, Result, Translatable, Value,
};
use laravel::event;
use serde::{Deserialize, Serialize};

/// A translation was stored on a model, before database persistence.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TranslationHasBeenSetEvent {
    /// The serialized model after the change.
    pub model: Value,
    /// The translated attribute, including any nested path.
    pub key: String,
    /// The locale that was changed.
    pub locale: String,
    /// The previous stored value, or an empty string when absent or null.
    pub old_value: Value,
    /// The value stored after the model's mutator ran.
    pub new_value: Value,
}

/// A mutable view of one model with request-local locale and settings.
#[derive(Debug)]
#[must_use]
pub struct Translations<'a, M> {
    model: &'a mut M,
    settings: &'a Translatable,
    locale: Option<String>,
}

impl<'a, M: HasTranslations> Translations<'a, M> {
    /// Borrow a model without changing its locale or stored translations.
    pub fn new(model: &'a mut M, settings: &'a Translatable) -> Self {
        Self {
            model,
            settings,
            locale: None,
        }
    }

    /// Borrow the underlying model, including raw translation columns.
    pub fn model(&self) -> &M {
        self.model
    }
    /// Mutably borrow the underlying model without applying translation hooks.
    pub fn model_mut(&mut self) -> &mut M {
        self.model
    }
    /// Set this view's locale. An empty locale uses the application settings.
    pub fn set_locale(&mut self, locale: impl Into<String>) -> &mut Self {
        self.locale = Some(locale.into());
        self
    }
    /// Set the locale when constructing a translation view.
    pub fn using_locale(mut self, locale: impl Into<String>) -> Self {
        self.set_locale(locale);
        self
    }
    /// Return this view's nonempty override, or the configured locale.
    pub fn get_locale(&self) -> &str {
        self.locale
            .as_deref()
            .filter(|locale| !locale.is_empty())
            .unwrap_or(&self.settings.locale)
    }
    /// Whether the key addresses a nested JSON field.
    pub fn is_nested_key(key: &str) -> bool {
        key.contains("->")
    }
    /// Return the model's ordered, deduplicated translatable attributes.
    pub fn get_translatable_attributes(&self) -> Vec<&str> {
        self.model.get_translatable_attributes()
    }
    /// Whether the model declares this exact key as translatable.
    pub fn is_translatable_attribute(&self, key: &str) -> bool {
        self.get_translatable_attributes().contains(&key)
    }
    fn guard(&self, key: &str) -> Result<()> {
        if self.is_translatable_attribute(key) {
            return Ok(());
        }
        Err(Error::AttributeIsNotTranslatable {
            attribute: key.into(),
            translatable: self
                .get_translatable_attributes()
                .into_iter()
                .map(str::to_owned)
                .collect(),
        })
    }

    fn translation_map(&self, key: &str) -> Result<Option<&Map<String, Value>>> {
        self.guard(key)?;
        let mut parts = key.split("->");
        let Some(mut value) = self
            .model
            .translation_attribute(parts.next().unwrap_or(key))
        else {
            return Ok(None);
        };
        for part in parts {
            match value {
                Value::Object(attributes) => {
                    let Some(nested) = attributes.get(part) else {
                        return Ok(None);
                    };
                    value = nested;
                }
                Value::Null => return Ok(None),
                Value::Array(values) if values.is_empty() => return Ok(None),
                _ => return Err(Error::InvalidTranslations(key.into())),
            }
        }
        match value {
            Value::Object(translations) => Ok(Some(translations)),
            Value::Null => Ok(None),
            Value::Array(values) if values.is_empty() => Ok(None),
            _ => Err(Error::InvalidTranslations(key.into())),
        }
    }

    fn allows_translation(&self, value: &Value) -> bool {
        (!value.is_null() || self.settings.allow_null_for_translation)
            && (value.as_str() != Some("") || self.settings.allow_empty_string_for_translation)
    }

    /// Return raw locale values in storage order, filtered by settings and optional locales.
    ///
    /// # Errors
    /// Returns an error for undeclared attributes or malformed translation maps.
    pub fn get_translations(
        &self,
        key: &str,
        allowed_locales: Option<&[&str]>,
    ) -> Result<Map<String, Value>> {
        Ok(self
            .translation_map(key)?
            .into_iter()
            .flat_map(Map::iter)
            .filter(|(locale, value)| {
                self.allows_translation(value)
                    && allowed_locales.is_none_or(|allowed| allowed.contains(&locale.as_str()))
            })
            .map(|(locale, value)| (locale.clone(), value.clone()))
            .collect())
    }

    /// Return filtered locale maps for every declared translatable attribute.
    ///
    /// # Errors
    /// Returns an error if a declared attribute contains a malformed translation map.
    pub fn all_translations(&self, allowed_locales: Option<&[&str]>) -> Result<Attributes> {
        self.get_translatable_attributes()
            .into_iter()
            .map(|key| {
                Ok((
                    key.into(),
                    Value::Object(self.get_translations(key, allowed_locales)?),
                ))
            })
            .collect()
    }

    /// Return this attribute's allowed locales in storage order.
    ///
    /// # Errors
    /// Returns an error for undeclared attributes or malformed translation maps.
    pub fn get_translated_locales(&self, key: &str) -> Result<Vec<String>> {
        Ok(self
            .translation_map(key)?
            .into_iter()
            .flat_map(Map::iter)
            .filter(|(_, value)| self.allows_translation(value))
            .map(|(locale, _)| locale.clone())
            .collect())
    }

    /// Return the ordered, deduplicated union of allowed locales across attributes.
    ///
    /// # Errors
    /// Returns an error if a declared attribute contains a malformed translation map.
    pub fn locales(&self) -> Result<Vec<String>> {
        let mut locales = Vec::new();
        for key in self.get_translatable_attributes() {
            for locale in self.get_translated_locales(key)? {
                if !locales.contains(&locale) {
                    locales.push(locale);
                }
            }
        }
        Ok(locales)
    }

    /// Check a locale without fallback. `None` or an empty locale uses this view's locale.
    ///
    /// Null never counts as present, even when allowed in locale maps.
    ///
    /// # Errors
    /// Returns an error for undeclared attributes or malformed translation maps.
    pub fn has_translation(&self, key: &str, locale: Option<&str>) -> Result<bool> {
        let locale = locale
            .filter(|locale| !locale.is_empty())
            .unwrap_or_else(|| self.get_locale());
        Ok(self
            .translation_map(key)?
            .and_then(|translations| translations.get(locale))
            .is_some_and(|value| !value.is_null() && self.allows_translation(value)))
    }

    /// Read one translation with accessors applied and optional locale fallback.
    ///
    /// Fallback priority is model, package, then application. Only the first configured
    /// fallback is tried; `fallback_any` then permits the first allowed stored locale.
    /// A missing value is an empty string, or null when allowed or the column is null.
    ///
    /// # Errors
    /// Returns an error for undeclared attributes, malformed maps, serialization, or accessors.
    pub fn get_translation(
        &self,
        key: &str,
        locale: &str,
        use_fallback_locale: bool,
    ) -> Result<Value> {
        let translations = self.translation_map(key)?;
        let get = |locale: &str| {
            translations
                .and_then(|translations| translations.get(locale))
                .filter(|value| self.allows_translation(value))
        };
        let mut normalized = locale;
        if get(locale).is_none() && use_fallback_locale {
            let fallback = self
                .model
                .get_fallback_locale()
                .or(self.settings.fallback_locale.as_deref())
                .or(self.settings.app_fallback_locale.as_deref());
            if let Some(fallback) = fallback.filter(|fallback| get(fallback).is_some()) {
                normalized = fallback;
            } else if self.settings.fallback_any
                && let Some((first, _)) = translations
                    .into_iter()
                    .flat_map(Map::iter)
                    .find(|(_, value)| self.allows_translation(value))
            {
                normalized = first;
            }
        }
        let base = key.split_once("->").map_or(key, |(column, _)| column);
        let mut translation = if self
            .model
            .translation_attribute(base)
            .is_none_or(Value::is_null)
        {
            Value::Null
        } else {
            get(normalized)
                .filter(|value| !value.is_null())
                .cloned()
                .unwrap_or_else(|| {
                    if self.settings.allow_null_for_translation {
                        Value::Null
                    } else {
                        Value::String(String::new())
                    }
                })
        };
        if normalized != locale
            && let Some(callback) = &self.settings.missing_key_callback
        {
            // An expected callback failure must not turn a successful fallback into an error.
            if let Ok(Some(replacement)) = callback(&MissingTranslation {
                model: serde_json::to_value(&*self.model)?,
                key,
                locale,
                fallback_translation: &translation,
                fallback_locale: normalized,
            }) {
                translation = Value::String(replacement);
            }
        }
        self.model.access_translation(key, translation)
    }

    /// Alias for [`Self::get_translation`].
    ///
    /// # Errors
    /// Propagates translation lookup, serialization, and accessor errors.
    pub fn translate(&self, key: &str, locale: &str, use_fallback_locale: bool) -> Result<Value> {
        self.get_translation(key, locale, use_fallback_locale)
    }
    /// Read a translation, allowing the configured fallback policies.
    ///
    /// # Errors
    /// Propagates translation lookup, serialization, and accessor errors.
    pub fn get_translation_with_fallback(&self, key: &str, locale: &str) -> Result<Value> {
        self.get_translation(key, locale, true)
    }
    /// Read only the requested locale, without fallback or missing-key callbacks.
    ///
    /// # Errors
    /// Propagates translation lookup and accessor errors.
    pub fn get_translation_without_fallback(&self, key: &str, locale: &str) -> Result<Value> {
        self.get_translation(key, locale, false)
    }

    /// Exposed JSON fields pass through unchanged; translated fields use this view's locale.
    ///
    /// # Errors
    /// Propagates translation lookup, serialization, and accessor errors.
    pub fn get_attribute(&self, key: &str) -> Result<Value> {
        if self.is_translatable_attribute(key) {
            self.get_translation(key, self.get_locale(), self.model.use_fallback_locale())
        } else {
            Ok(read_model_path(self.model, key)
                .cloned()
                .unwrap_or(Value::Null))
        }
    }

    /// Set the current locale, merge an object as a locale map, or clear an empty list.
    /// Non-translatable exposed JSON fields are written directly.
    ///
    /// # Errors
    /// Propagates column, translation-map, mutator, serialization, and listener errors.
    pub async fn set_attribute(&mut self, key: &str, value: impl Into<Value>) -> Result<&mut Self> {
        let value = value.into();
        if !self.is_translatable_attribute(key) {
            write_model_path(self.model, key, value)?;
            return Ok(self);
        }
        match value {
            Value::Object(translations) => self.set_translations(key, translations).await,
            Value::Array(values) if values.is_empty() => {
                self.set_translations(key, Map::new()).await
            }
            value => {
                let locale = self.get_locale().to_owned();
                self.set_translation(key, &locale, value).await
            }
        }
    }

    /// Mutate and store one locale, then dispatch [`TranslationHasBeenSetEvent`].
    ///
    /// This edits the model, not the database. Run inside an application scope.
    /// Listener failures leave the in-memory change in place.
    ///
    /// # Errors
    /// Propagates column, translation-map, mutator, serialization, and listener errors.
    pub async fn set_translation(
        &mut self,
        key: &str,
        locale: &str,
        value: impl Into<Value>,
    ) -> Result<&mut Self> {
        let mut translations = self.get_translations(key, None)?;
        let old_value = translations
            .get(locale)
            .filter(|value| !value.is_null())
            .cloned()
            .unwrap_or_else(|| Value::String(String::new()));
        let value = self
            .model
            .mutate_translation(key, locale, value.into(), self.settings)?;
        translations.insert(locale.into(), value.clone());
        write_model_path(self.model, key, Value::Object(translations))?;
        let payload = TranslationHasBeenSetEvent {
            model: serde_json::to_value(&*self.model)?,
            key: key.into(),
            locale: locale.into(),
            old_value,
            new_value: value,
        };
        event::dispatch(payload).await?;
        Ok(self)
    }

    /// Merge locale values; an empty map clears this field, including nested fields.
    ///
    /// # Errors
    /// Propagates setter errors. Earlier locales remain changed if a later setter fails.
    pub async fn set_translations(
        &mut self,
        key: &str,
        translations: Map<String, Value>,
    ) -> Result<&mut Self> {
        self.guard(key)?;
        if translations.is_empty() {
            write_model_path(self.model, key, Value::Object(Map::new()))?;
        } else {
            for (locale, value) in translations {
                self.set_translation(key, &locale, value).await?;
            }
        }
        Ok(self)
    }

    /// Remove the old map, then set the supplied locale values.
    ///
    /// # Errors
    /// Propagates removal and setter errors. Changes before an error are not rolled back.
    pub async fn replace_translations(
        &mut self,
        key: &str,
        translations: Map<String, Value>,
    ) -> Result<&mut Self> {
        self.forget_translations(key, false).await?;
        self.set_translations(key, translations).await
    }

    /// Remove one locale, replaying mutators and events for retained translations.
    ///
    /// # Errors
    /// Propagates lookup and setter errors. Changes before an error are not rolled back.
    pub async fn forget_translation(&mut self, key: &str, locale: &str) -> Result<&mut Self> {
        let mut translations = self.get_translations(key, None)?;
        translations.shift_remove(locale);
        write_model_path(self.model, key, Value::Object(Map::new()))?;
        self.set_translations(key, translations).await
    }

    /// Remove allowed locales, replaying setters and events for retained translations.
    /// Set `as_null` to write JSON null after removal instead of leaving the map.
    ///
    /// # Errors
    /// Propagates lookup, column, and setter errors. Earlier changes are not rolled back.
    pub async fn forget_translations(&mut self, key: &str, as_null: bool) -> Result<&mut Self> {
        self.guard(key)?;
        for locale in self.get_translated_locales(key)? {
            self.forget_translation(key, &locale).await?;
        }
        if as_null {
            write_model_path(self.model, key, Value::Null)?;
        }
        Ok(self)
    }

    /// Remove one locale from every translatable attribute.
    ///
    /// # Errors
    /// Propagates removal errors. Earlier attributes remain changed on failure.
    pub async fn forget_all_translations(&mut self, locale: &str) -> Result<&mut Self> {
        let keys: Vec<_> = self
            .get_translatable_attributes()
            .into_iter()
            .map(str::to_owned)
            .collect();
        for key in keys {
            self.forget_translation(&key, locale).await?;
        }
        Ok(self)
    }

    /// Presentation form with accessors applied to every locale. Persistence stays raw.
    ///
    /// # Errors
    /// Returns an error for non-object model serialization, invalid maps, or accessor failures.
    pub fn to_array(&self) -> Result<Attributes> {
        let Value::Object(mut attributes) = serde_json::to_value(&*self.model)? else {
            return Err(Error::InvalidModel);
        };
        for key in self.get_translatable_attributes() {
            let translations = self
                .get_translations(key, None)?
                .into_iter()
                .map(|(locale, value)| Ok((locale, self.model.access_translation(key, value)?)))
                .collect::<Result<Map<_, _>>>()?;
            write_path(&mut attributes, key, Value::Object(translations));
        }
        Ok(attributes)
    }

    /// Presentation form replacing locale maps with current-locale values.
    ///
    /// # Errors
    /// Returns an error for non-object model serialization or failed translation reads.
    pub fn to_localized_array(&self) -> Result<Attributes> {
        let Value::Object(mut attributes) = serde_json::to_value(&*self.model)? else {
            return Err(Error::InvalidModel);
        };
        for key in self.get_translatable_attributes() {
            write_path(&mut attributes, key, self.get_attribute(key)?);
        }
        Ok(attributes)
    }
}

fn read_model_path<'a>(model: &'a impl HasTranslations, key: &str) -> Option<&'a Value> {
    let mut parts = key.split("->");
    let mut value = model.translation_attribute(parts.next()?)?;
    for part in parts {
        value = value.as_object()?.get(part)?;
    }
    Some(value)
}

fn write_model_path(model: &mut impl HasTranslations, key: &str, value: Value) -> Result<()> {
    let (column, path) = key.split_once("->").unwrap_or((key, ""));
    let target = model.translation_attribute_mut(column)?;
    if path.is_empty() {
        *target = value;
    } else {
        if !target.is_object() {
            *target = Value::Object(Map::new());
        }
        write_path(
            target.as_object_mut().expect("converted to object"),
            path,
            value,
        );
    }
    Ok(())
}

fn write_path(attributes: &mut Attributes, key: &str, value: Value) {
    let mut parts = key.split("->").peekable();
    let mut attributes = attributes;
    while let Some(part) = parts.next() {
        if parts.peek().is_none() {
            attributes.insert(part.into(), value);
            return;
        }
        let entry = attributes.entry(part).or_insert(Value::Null);
        if !entry.is_object() {
            *entry = Value::Object(Map::new());
        }
        attributes = entry
            .as_object_mut()
            .expect("entry was converted to object");
    }
}
