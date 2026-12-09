---
title: Installation & setup
weight: 4
---

This package uses `laravel-rust` >=0.1.0, <1.0 and Rust 1.99+. Install version 0.1.5 from crates.io:

```toml
[dependencies]
laravel = { package = "laravel-rust", version = ">=0.1.0, <1.0", default-features = false, features = ["database-sqlite"] }
spatie-laravel-translatable = "0.1.5"
serde_json = "1"
```

Version 0.1.2 keeps the same configuration, model APIs and database feature defaults as 0.1.1. No application or database changes are needed.

No database driver is enabled by default. Select `database-sqlite`, `database-mysql`, or `database-postgres` on this package, or enable the corresponding feature on your application's `laravel-rust` dependency as above. SQLite is only a development dependency for this package's own tests and examples; PostgreSQL and MySQL applications do not pull it in through Translatable.

## Making a model translatable

Use the real model macro and JSON cast. Each translatable column contains a locale map. The two reference methods connect the package to your typed model fields; they do not implement persistence.

```rust
use laravel::db::Json;
use laravel::model::model;
use spatie_translatable::{Error, HasTranslations, Result, Value};

#[model]
pub struct NewsItem {
    pub id: i64,
    pub name: Json<Value>,
    pub meta: Json<Value>,
}

impl HasTranslations for NewsItem {
    const TRANSLATABLE: &'static [&'static str] = &["name", "meta->description"];

    fn translation_attribute(&self, column: &str) -> Option<&Value> {
        match column {
            "name" => Some(&self.name.0),
            "meta" => Some(&self.meta.0),
            _ => None,
        }
    }

    fn translation_attribute_mut(&mut self, column: &str) -> Result<&mut Value> {
        match column {
            "name" => Ok(&mut self.name.0),
            "meta" => Ok(&mut self.meta.0),
            _ => Err(Error::UnknownColumn(column.into())),
        }
    }
}
```

Create JSON columns inside a transaction:

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
pub async fn migrate() -> laravel::Result<()> {
    laravel::db::transaction(async |tx| {
        tx.schema().create("news_items", |table| {
            table.id();
            table.json("name");
            table.json("meta");
        }).await
    }).await
}
# #[tokio::main]
# async fn main() -> laravel::Result<()> {
# let app = support::application().await;
# app.scope(async || -> laravel::Result<()> {
# laravel::db::default_connection()?.schema().drop("news_items").await?;
# migrate().await?;
# let item = support::NewsItem::create().name(laravel::db::Json(serde_json::json!({"en":"Hello"}))).meta(laravel::db::Json(serde_json::json!({}))).await?;
# assert_eq!(item.name.0, serde_json::json!({"en":"Hello"}));
# Ok(()) }).await }
```

On Laravel Rust 0.2 and 0.3, declare `laravel::db::migrations!(fn migrations = "database/migrations");` at module level, then register it with `Application::configure().with_migrations(migrations())`. Laravel 0.1 uses the expression form `laravel::db::migrations!("database/migrations")`. Migration functions take `AnyTransaction` on 0.1 and 0.2, or `Transaction` on 0.3. The example above uses the schema API inside the application scope so it does not name either transaction type.

Run `migrate` before querying the model. The [complete example](https://github.com/spatie/laravel-translatable-rust/blob/main/examples/news.rs) shows boot, migrations, creates, updates, and reloads.

## Configuration

```rust
use laravel::{Application, config::Env};
use spatie_translatable::{Translatable, service_provider};

let app = Application::configure()
    .replace_env(Env::default())
    .with_providers(|providers| { providers.add(service_provider()); })
    .with_config(|config, _| {
        config.set(Translatable { locale: "nl".into(), ..Default::default() });
    })
    .create();
```

For request-specific locale changes, clone the settings value rather than the container's shared `Inject` handle:

```rust
# use laravel::{Application, config::Env};
# use spatie_translatable::{Translatable, service_provider};
# #[tokio::main]
# async fn main() {
# let app = Application::configure().replace_env(Env::default()).with_providers(|providers| { providers.add(service_provider()); }).create();
let mut settings = (*app.resolve::<Translatable>().await).clone();
settings.locale = "fr".into();
# assert_eq!(settings.locale, "fr");
# assert_eq!(app.resolve::<Translatable>().await.locale, "en");
# }
```

The provider preserves a typed section registered by an earlier provider. Application `with_config` callbacks run afterward and can replace it. The container resolves the final settings lazily; `with_services` can override the binding too.

Environment defaults use the native `Env` parser and validation:

- `APP_LOCALE` defaults to `en`.
- `APP_FALLBACK_LOCALE` defaults to `en`.
- `TRANSLATABLE_FALLBACK_LOCALE` selects an optional package fallback.
- `TRANSLATABLE_FALLBACK_ANY` defaults to `false`.
- `TRANSLATABLE_ALLOW_NULL` defaults to `false`.
- `TRANSLATABLE_ALLOW_EMPTY_STRING` defaults to `false`.
- `TRANSLATABLE_LOCALES` is a comma-separated list of search locales. Whitespace and empty entries are removed.

Callbacks belong in application code, not environment variables. The framework has no application translator service; the typed settings and per-view locale remain explicit.

## Custom models

`HasTranslations` works on your application's own native model. Keep custom fields, table names, and connections in `#[model]`, for example `#[model(table = "articles", connection = "content")]`. Register that connection with the framework's database configuration. Translation setters only edit the selected model's JSON columns; its native create, update, and query builders retain its connection.

Override the trait's `get_fallback_locale`, `use_fallback_locale`, `mutate_translation`, or `access_translation` methods for model-specific behavior. There is no package model, background job, model-class config key, or queue connection to override.
