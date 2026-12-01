---
title: Removing translations
weight: 2
---

Removal edits the model's JSON fields. Persist the edited columns with the real model update builder afterward, as described in [getting and setting translations](getting-and-settings-translations.md).

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::{HasTranslations, Translatable, json};
# #[tokio::main]
# async fn main() -> laravel::Result<()> {
# let app = support::application().await;
# app.scope(async || -> laravel::Result<()> {
# let mut item = NewsItem::create().name(laravel::db::Json(json!({"en":"Hello", "nl":"Hallo", "fr":"Bonjour"}))).meta(laravel::db::Json(json!({"description":{"en":"A book"},"sibling":17}))).await?;
# let settings = Translatable::default();
let mut draft = item.clone();
draft.translations(&settings)
    .forget_translation("name", "nl").await?
    .forget_all_translations("fr").await?
    .forget_translations("meta->description", true).await?;
item.update().name(draft.name).meta(draft.meta).await?;
# item.refresh().await?;
# assert_eq!(item.name.0, json!({"en":"Hello"}));
# assert_eq!(item.meta.0, json!({"description":null,"sibling":17}));
# Ok(()) }).await }
```

`forget_translations(key, false)` clears a field to `{}`; `true` clears it to JSON null. With `Json<Value>`, JSON null is not SQL NULL. Nested writes preserve sibling fields. Removing one locale replays setters and translation events for retained locales, matching the package's existing behavior.
