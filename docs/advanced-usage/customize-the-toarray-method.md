---
title: Serializing translations
weight: 1
---

The real model's Serde serialization includes raw locale maps. Keep these raw JSON values for persistence.

- `to_array()` returns all declared locale maps with `access_translation` applied to each value.
- `to_localized_array()` replaces each map with its current-locale value.
- Nested fields preserve their siblings. Other serialized model fields remain intact.

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
use spatie_translatable::{HasTranslations, Translatable, json};
# #[tokio::main]
# async fn main() -> laravel::Result<()> {
# let app = support::application().await;
# app.scope(async || -> laravel::Result<()> {
# let mut item = NewsItem::create().name(laravel::db::Json(json!({"en":"Hello", "nl":"Hallo"}))).meta(laravel::db::Json(json!({"description":{"en":"A book"},"sibling":17}))).await?;
let settings = Translatable { locale: "nl".into(), ..Default::default() };
let translations = item.translations(&settings);

assert_eq!(translations.to_array()?["name"], json!({"en":"Hello", "nl":"Hallo"}));
assert_eq!(translations.to_localized_array()?["name"], json!("Hallo"));
# assert_eq!(translations.to_localized_array()?["meta"], json!({"description":"A book", "sibling":17}));
# assert_eq!(translations.model().name.0, json!({"en":"Hello", "nl":"Hallo"}));
# Ok(()) }).await }
```

Customize the returned map in application code rather than overriding framework serialization. Never pass a localized presentation map to a create/update builder: doing so would discard the other locales.
