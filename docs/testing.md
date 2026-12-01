---
title: Testing
weight: 99
---

Run these checks from the package directory:

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-targets --all-features
cargo test --locked --workspace --doc --all-features
cargo doc --locked --workspace --no-deps --all-features
sh scripts/check-features
```

Set `RUSTDOCFLAGS` to `-D warnings` when running the documentation commands. In POSIX shells, prefix each command with `RUSTDOCFLAGS='-D warnings'`. In PowerShell, first run `$env:RUSTDOCFLAGS = '-D warnings'`.

Run `./scripts/check` for all package checks and the runnable `news` example. Tests boot the real framework, migrate SQLite with `db::migrations!`, and use real model creates, JSON casts, typed updates, queries, pagination, providers, and event listeners. Native `#[laravel::test]`, `refresh_database`, and `event::fake` check event payloads, translation maps, and locale unions. A custom application model persists on its named connection while the default connection has no translation table. A file-backed test drops and reopens the application to verify persisted translations and migration history.

Check the minimum supported Rust version:

```sh
rustup toolchain install 1.99.0 --profile minimal
cargo +1.99.0 test --locked --workspace --all-targets --all-features
cargo +1.99.0 test --locked --workspace --doc --all-features
```

Check security advisories:

```sh
cargo install cargo-audit --locked
cargo audit
```

Install `cargo-machete` with `cargo install cargo-machete --locked`, then run `./scripts/audit` to check both security advisories and unused dependencies. An audit requires access to the RustSec advisory database.

CI runs stable checks on Linux, macOS and Windows, and separate MSRV and audit jobs on Linux. Backend jobs execute the native translation, event, factory, and query tests on PostgreSQL 17 and MySQL 8.4. To run them locally, set `TEST_DATABASE_URL` to a disposable database on a server where the user can create test databases, then run `cargo test --locked --test framework --no-default-features --features database-postgres` (or `database-mysql`). `refresh_database` owns the isolated database copies. The custom-connection regression still uses its separate SQLite decoy and content databases.

`sh scripts/check-features` checks the driverless dependency graph and compiles isolated SQLite-only, MySQL-only, and PostgreSQL-only consumers without this package's development dependencies. It also compiles a no-default-features package consumer whose application selects PostgreSQL directly. Every graph rejects unsolicited drivers. An all-features package test alone cannot prove this because development dependencies enable SQLite.

Laravel's published `laravel-rust-database` 0.1.0 does not compile with zero concrete drivers because its backend-dispatch matches are empty. The driverless graph check proves that this package does not select a driver; it does not claim a driverless build works. Applications must select a backend before compiling model code.

docs.rs builds explicitly select `database-sqlite` through package metadata. CI's rustdoc command selects the public backend features with `--all-features`. Neither choice enables a backend for consumers.

- Public Git dependencies need no credentials. CI optionally uses `SPATIE_GITHUB_TOKEN` when configured.
- The README and database guides run against isolated in-memory SQLite databases during doctests. Their hidden setup uses the same model, migrations, and application as the `news` example.
- Rustdoc and Clippy reject warnings, including missing public documentation and pedantic Clippy checks.
- Run `cargo package --locked --features database-sqlite` to verify a registry archive without publishing it. Select a concrete backend for archive verification too.
