use crate::{Error, Map, Result, Value};

/// Build a locale map for model factories.
///
/// A list supplies one value per locale; other JSON values repeat.
/// Duplicate locales retain the last supplied value.
///
/// # Errors
/// Returns [`Error::FactoryLengthMismatch`] when a list has a different length than `locales`.
///
/// # Examples
/// ```
/// use spatie_translatable::{factory_translations, json};
///
/// let values = factory_translations(&["en", "nl"], json!(["Hello", "Hallo"]))?;
/// assert_eq!(json!(values), json!({"en":"Hello", "nl":"Hallo"}));
/// # Ok::<(), spatie_translatable::Error>(())
/// ```
pub fn factory_translations(
    locales: &[&str],
    value: impl Into<Value>,
) -> Result<Map<String, Value>> {
    let value = value.into();
    let values = if let Value::Array(values) = value {
        if values.len() != locales.len() {
            return Err(Error::FactoryLengthMismatch {
                locales: locales.len(),
                values: values.len(),
            });
        }
        values
    } else {
        vec![value; locales.len()]
    };
    Ok(locales
        .iter()
        .zip(values)
        .map(|(locale, value)| ((*locale).into(), value))
        .collect())
}
