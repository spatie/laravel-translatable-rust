---
title: Getting and setting translations
weight: 1
---

Prepare a real model as shown in [installation](../installation-setup.md). Run mutations inside a request, command, or `Application::scope`. The setter awaits typed translation listeners but does not save the model.

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
use spatie_translatable::{HasTranslations, Translatable, json};
# #[tokio::main]
# async fn main() -> laravel::Result<()> {
# let app = support::application().await;
# app.scope(async || -> laravel::Result<()> {
# let mut item = NewsItem::create().name(laravel::db::Json(json!({}))).meta(laravel::db::Json(json!({}))).await?;
let settings = Translatable { locale: "nl".into(), ..Default::default() };
let mut draft = item.clone();
draft.translations(&settings)
    .set_attribute("name", "Hallo").await?
    .set_translation("name", "en", "Hello").await?;
item.update().name(draft.name).await?;

let t = item.translations(&settings);
assert_eq!(t.get_attribute("name")?, json!("Hallo"));
assert_eq!(t.get_translation("name", "en", false)?, json!("Hello"));
assert_eq!(t.get_translated_locales("name")?, ["nl", "en"]);
assert!(t.has_translation("name", Some("en"))?);
# Ok(()) }).await }
```

Use a draft clone before the typed `update()` builder. The framework does not track assignments made directly to struct fields; setting a field to its already-mutated value produces no change to persist. For new rows, use `NewsItem::create().name(Json(json!({"en":"Hello"}))).meta(Json(json!({}))).await?`.

- `set_attribute` merges objects as locale maps. Scalars and nonempty lists set the current locale. Empty objects and lists clear the field.
- `set_translation` stores any JSON value, including objects and lists, for one locale.
- `get_translations("name", None)` returns a locale map without accessors. Pass `Some(&["en", "nl"])` to filter it.
- `all_translations(None)` returns all declared fields; `locales()` returns their ordered locale union.
- `using_locale("fr")` overrides only that view; an empty override uses `settings.locale`.

Use typed fields directly for ordinary model attributes. The translation view's mutable column references expose only JSON columns selected by your `HasTranslations` implementation.
