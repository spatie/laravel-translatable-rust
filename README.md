# JSON translations for models

JSON-backed translations for `laravel-rust` 0.1.0 models. Install from Git; this package is not published to crates.io.

- Store locale maps in ordinary JSON columns, without an extra translation table.
- Select a locale per request or view, with configurable fallbacks.
- Translate nested JSON fields and apply model-specific getter/setter hooks.
- Filter and paginate translated models with native SQL query scopes.

## Installation

Requires Rust 1.99 or newer and a C compiler for SQLite:

```toml
[dependencies]
laravel = { package = "laravel-rust", version = "=0.1.0", default-features = false, features = ["database-sqlite"] }
spatie-laravel-translatable = { git = "https://github.com/spatie/laravel-translatable-rust", branch = "main" }
serde_json = "1"
```

Declare your model with `#[laravel::model::model]`, use `laravel::db::Json<serde_json::Value>` columns, and implement `HasTranslations` to expose references to those columns. See [installation and setup](docs/installation-setup.md) for the complete model.

## Usage

Run mutations inside a framework request, command, or `Application::scope`. Setters are async because they await the real event dispatcher.

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
use spatie_translatable::{HasTranslations, Translatable, TranslationQuery, json};

# #[tokio::main]
# async fn main() -> laravel::Result<()> {
# let app = support::application().await;
# app.scope(async || -> laravel::Result<()> {
# let mut item = NewsItem::create().name(laravel::db::Json(json!({}))).meta(laravel::db::Json(json!({}))).await?;
let settings = Translatable { locale: "nl".into(), ..Default::default() };
let mut draft = item.clone();
draft.translations(&settings)
    .set_translation("name", "en", "Name in English").await?
    .set_translation("name", "nl", "Naam in het Nederlands").await?;

item.update().name(draft.name).await?;
let mut loaded = NewsItem::find_or_fail(item.id).await?;
assert_eq!(loaded.translations(&settings).get_attribute("name")?, json!("Naam in het Nederlands"));

let matches = NewsItem::query()
    .where_translation_like(&["name"], "English", Some(&["en"]), &settings)
    .get().await?;
# assert_eq!(matches.len(), 1);
# assert_eq!(matches[0].id, item.id);
# Ok(()) }).await }
```

Setters change model fields, not the database. Edit a clone, then pass its changed JSON columns to the original model's typed `update()` builder. The framework compares against the original model, so updating an already-mutated field to its own value would not persist the change. Creates can take locale maps directly through `Json(json!({...}))`.

The runnable [`news` example](examples/news.rs) boots the application, runs a real migration, creates and updates a model, reloads it, and queries its translations.

## Locale and framework limits

The framework has no localization subsystem. Register `service_provider()` to load `APP_LOCALE`, `APP_FALLBACK_LOCALE`, and the package's environment defaults into typed settings. You can also set `Translatable.locale` and `app_fallback_locale` explicitly, or use a per-view `using_locale("nl")`. The provider uses `spatie-laravel-package-tools` and a lazy native singleton. Application config and container overrides take precedence.

SQLite is enabled and tested. Query scopes use the framework's JSON path grammar and typed SQL bindings. Locale identifiers used in queries should be application-approved language tags such as `en`, `nl`, or `pt-BR`, not arbitrary JSON keys containing path operators. Other database drivers are not verified here.

Models belong to your application. Implement `HasTranslations` on any native model, including one with a custom table, connection, extra fields, or fallback hooks. This package supplies no concrete model or queue job to replace.

## Testing

```sh
./scripts/check
cargo run --locked --example news
```

Tests use the actual application, model macro, JSON casts, migration runner, SQLite database, query builder, event listeners, and service provider. Native `#[laravel::test]`, `refresh_database`, and `event::fake` cover translation maps and events. Tests also cover custom model connections, database reopen, fallbacks, nested writes, SQL filtering and pagination, and listener failures.

CI runs the same checks on Linux, macOS, and Windows, plus Rust 1.99 and dependency audits. See [testing](docs/testing.md) and the [guide index](docs/_index.md).

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) and the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/).

Using an AI coding agent? Load Apollo's [rust-best-practices skill](https://github.com/apollographql/skills/tree/main/skills/rust-best-practices) when writing or reviewing code in this package.

## Security Vulnerabilities

Report vulnerabilities privately using the instructions in [SECURITY.md](SECURITY.md).

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [All contributors](https://github.com/spatie/laravel-translatable-rust/graphs/contributors)

## License

MIT. See [LICENSE.md](LICENSE.md).
