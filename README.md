# JSON translations for Rust models

Store translations in ordinary JSON columns without an extra translation table. Select a locale per request, configure fallbacks, and query translated fields.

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
    .set_translation("name", "en", "Name in English").await?
    .set_translation("name", "nl", "Naam in het Nederlands").await?;

item.update().name(draft.name).await?;
# let mut loaded = NewsItem::find_or_fail(item.id).await?;
# assert_eq!(loaded.translations(&settings).get_attribute("name")?, json!("Naam in het Nederlands"));
# Ok(()) }).await }
```

Here, `item` is an application model implementing `HasTranslations`.

## Support us

[<img src="https://spatie.be/github-ad-image/laravel-translatable-rust.jpg" width="419px" />](https://spatie.be/github-ad-click/laravel-translatable-rust)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Documentation

All documentation is available [on our documentation site](https://spatie.be/docs/laravel-translatable-rust/v1/introduction).

You can install the package with Cargo:

```sh
cargo add spatie-laravel-translatable
```

Requires Rust 1.99 or newer and `laravel-rust` 0.1.4 or a later compatible patch. Version 0.1.3 keeps the existing configuration and model APIs.

Enable a database driver in your application, or select this package's `database-sqlite`, `database-mysql`, or `database-postgres` feature. No driver is enabled by default.

## Testing

```sh
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
```

## Changelog

Please see [CHANGELOG](CHANGELOG.md) for more information on what has changed recently.

## Contributing

Please see [CONTRIBUTING](CONTRIBUTING.md) for details.

## Security vulnerabilities

Please review [our security policy](SECURITY.md) on how to report security vulnerabilities.

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [All Contributors](https://github.com/spatie/laravel-translatable-rust/graphs/contributors)

## License

The MIT License (MIT). Please see [License File](LICENSE.md) for more information.
