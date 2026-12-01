---
title: Handling missing translations
weight: 7
---

The framework has no localization subsystem. Configure this package's locale and fallback explicitly; it does not read `app.locale` or register a replacement framework translator.

```rust
use spatie_translatable::Translatable;
let mut settings = Translatable { locale: "nl".into(), ..Default::default() };
settings.fallback(Some("fr".into()), true, None);
assert_eq!(settings.fallback_locale.as_deref(), Some("fr"));
```

Fallback priority is:

1. The model's `get_fallback_locale()`.
2. `settings.fallback_locale`.
3. `settings.app_fallback_locale`.

The first configured locale wins. If that locale has no value, lower-priority fallback settings are not tried. With `fallback_any`, the first stored allowed locale is the last resort.

Override `use_fallback_locale()` on the model to disable automatic fallback in `get_attribute`. An explicit `get_translation(key, locale, true)` still requests it. `get_translation_without_fallback` never falls back.

- Null and empty strings are filtered by default. Enable `allow_null_for_translation` or `allow_empty_string_for_translation` to retain them.
- An allowed null or empty requested translation prevents fallback.
- Zero and false are always valid.
- `has_translation` excludes null even when null reads are allowed.

The missing-key callback runs only when another locale was selected. Returning `Ok(Some(string))` replaces the displayed value; `Ok(None)` or `Err` preserves the fallback. It receives the serialized model, key, requested locale, selected locale, and selected value. Panics are not caught.

```rust
use std::sync::Arc;
use spatie_translatable::Translatable;
let mut settings = Translatable::default();
settings.fallback(None, false, Some(Arc::new(|missing| {
    eprintln!("Missing {} in {}", missing.key, missing.locale);
    Ok(None)
})));
```
