---
title: Upgrading
weight: 3
---

The package depends on `laravel-rust` >=0.3.0, <1.0. Rust 1.99+ is required.

## Upgrading to 0.1.6

Package Tools 0.1.10 gives this package a distinct provider type so nested providers work on Laravel Rust 0.4. Update dependencies with `cargo update`. The `service_provider()` signature, configuration and model APIs remain unchanged. Laravel Rust 0.1 and 0.2 are no longer supported.

## From 0.1.0 to 0.1.1

Enable your database driver explicitly. Translatable no longer enables SQLite for every application. Choose `database-sqlite`, `database-mysql`, or `database-postgres` on this package, or the matching feature on `laravel-rust`. Model traits, translation methods, hooks, and import names are unchanged.

## Earlier development versions

- Rename the Cargo dependency to `spatie-laravel-translatable`. The library import remains `spatie_translatable`.
- Register `service_provider()` instead of `TranslatableServiceProvider`. It preserves existing typed configuration and reads environment defaults when no section exists.
- Replace manual `Model` implementations and attribute bags with `#[laravel::model::model]` and typed `Json<Value>` columns.
- Implement `translation_attribute` and `translation_attribute_mut` for each JSON column instead of exposing a flattened attribute map.
- Drop the `events` argument from `translations`. Await setters and removals inside a real application scope. Register typed `Event<TranslationHasBeenSetEvent>` listeners.
- Replace `Models::save/find` with model create/update/find builders. Edit a clone, then submit its columns through the original model's typed update builder so change detection works.
- Apply scopes directly to the real model or table builder; they now consume and return it. Pass native comparison values such as strings or integers.
- `Comparison::Like` now explicitly means case-sensitive matching; use `LikeInsensitive` for the framework's default LIKE behavior.
- Configure `Translatable` with the real typed config/container. The framework has no locale subsystem; explicitly set this package's locale/fallback settings per application or request.
- Use application-approved language tags in query locales. The framework's path grammar cannot represent every arbitrary literal JSON key supported by the old stand-in.

Back up stored translations before changing the schema. Read and verify representative records before migrating production data.
