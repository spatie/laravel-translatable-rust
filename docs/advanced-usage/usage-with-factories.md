---
title: Usage with factories
weight: 1
---

`factory_translations` repeats a scalar or object for each locale, or zips a list with the locales. Different list lengths return `Error::FactoryLengthMismatch`. Duplicate locale keys retain the last value.

```rust
use spatie_translatable::{factory_translations, json};
let translations = factory_translations(&["en", "nl"], json!(["Hello", "Hallo"]))?;
assert_eq!(json!(translations), json!({"en":"Hello", "nl":"Hallo"}));
# Ok::<(), spatie_translatable::Error>(())
```

Define a native factory next to your model. A state can use `factory_translations` to prepare the JSON column before creation. Return the helper's error when locale and value counts differ.

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
use laravel::db::Json;
use laravel::model::{Faker, IntoCreate, factory};
use spatie_translatable::{factory_translations, json};

#[factory(NewsItem)]
pub struct NewsItemFactory;

impl NewsItemFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<NewsItem> {
        NewsItem::create()
            .name(Json(json!({"en": "Default"})))
            .meta(Json(json!({})))
    }

    pub fn bilingual(self) -> spatie_translatable::Result<Self> {
        let names = factory_translations(&["en", "nl"], json!(["Hello", "Hallo"]))?;
        Ok(self.state(move |item, _| item.name(Json(json!(names)))))
    }
}

# #[tokio::main]
# async fn main() -> laravel::Result<()> {
# let app = support::application().await;
# app.scope(async || -> laravel::Result<()> {
let item = NewsItem::factory().bilingual()?.create().await?;
# let loaded = NewsItem::find_or_fail(item.id).await?;
# assert_eq!(loaded.name.0, json!({"en":"Hello", "nl":"Hallo"}));
# Ok(()) }).await }
```

States run after the definition. Native model hooks and events still run when `create()` persists the model. For a one-off override, chain a typed setter after `create()`.
