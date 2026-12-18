# Changelog

## 0.1.6 - 2026-12-18

- Require Package Tools 0.1.10 and Laravel Rust 0.3 or later.
- Identify this package by its `Translatable` type so Laravel Rust 0.4 retains its defaults and service when nested alongside other packages.
- Keep the public provider function signature unchanged.

## 0.1.4

- Add `get_translation_from_value` and `set_translation_in_value` to read and write raw JSON locale maps without a model, for rows read through query builders. Model translation reads and setters now delegate to them; their behavior is unchanged.

## 0.1.3

- Allow Laravel Rust and package-tools releases below 1.0 while retaining the existing minimum versions.
- Add lowest/latest Laravel Rust compatibility checks and refresh the yanked pin-project-lite lockfile dependency.

## 0.1.2

- Keep locale environment parsing warning-free on current stable Clippy without raising the Rust 1.99 minimum or changing configuration behavior.

## 0.1.1

- Leave database driver selection to the application. Add opt-in `database-sqlite`, `database-mysql`, and `database-postgres` features.
- Use the native testing application defaults and document a working native factory with a translated state.
- Check downstream no-default driver contracts and run native translation tests on PostgreSQL and MySQL as well as SQLite.

## 0.1.0

- Document all public contracts and enforce pedantic Clippy, missing-docs, and missing-Debug checks.
- Borrow locale maps during reads and move serialized model objects instead of cloning them.
- Accept non-Clone native query values and avoid collecting default search locales when explicit locales are supplied.
- Run the README and database usage guides against isolated SQLite databases during doctests.
- Rename the Cargo package to `spatie-laravel-translatable`, retaining `spatie_translatable` imports.
- Replace the provider type with `service_provider()`, backed by package-tools and environment-aware typed defaults. Preserve existing config and application container overrides.
- Add native test-harness, database-refresh, event-fake, and custom model connection coverage.
- Replace local framework contracts/runtime with the real `laravel-rust` 0.1.0 models, JSON casts, migrations, query builders, typed events, and service providers.
- Require Rust 1.99+, await translation mutations, and use explicit package locale settings because the framework has no localization subsystem.
- Exercise real SQLite migrations and ORM persistence, including database reopen, grouped query pagination, and real event listeners.
- Reject malformed nested translation parents instead of silently replacing their stored data.
- JSON-backed model translations with locale selection, filtering, and fallback.
- Nested fields, getter/setter hooks, events, factories, and presentation views.
- SQL-backed locale and value scopes, including grouped partial-value searches.
- Rust 2024 / MSRV 1.99, real framework integration tests, and checked guides.
