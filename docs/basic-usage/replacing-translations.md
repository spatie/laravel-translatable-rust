---
title: Replacing translations
weight: 3
---

`set_translations` merges locale maps. `replace_translations` removes the old map before setting the new one.

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
use spatie_translatable::{HasTranslations, Translatable, json};
# #[tokio::main]
# async fn main() -> laravel::Result<()> {
# let app = support::application().await;
# app.scope(async || -> laravel::Result<()> {
# let mut item = NewsItem::create().name(laravel::db::Json(json!({"nl":"Hallo"}))).meta(laravel::db::Json(json!({}))).await?;
let settings = Translatable::default();
let mut draft = item.clone();
let replacement = json!({"en":"Hello", "es":"Hola"});
draft.translations(&settings)
    .replace_translations("name", replacement.as_object().unwrap().clone()).await?;
item.update().name(draft.name).await?;
# item.refresh().await?;
# assert_eq!(item.name.0, replacement);
# Ok(()) }).await }
```

As with setters, replacement awaits the real event dispatcher inside an application scope. It does not persist until you update the model.
