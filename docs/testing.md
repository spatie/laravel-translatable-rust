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

CI runs stable checks on Linux, macOS and Windows, and separate MSRV and audit jobs on Linux.

- Public Git dependencies need no credentials. CI optionally uses `SPATIE_GITHUB_TOKEN` when configured.
- The README and database guides run against isolated in-memory SQLite databases during doctests. Their hidden setup uses the same model, migrations, and application as the `news` example.
- Rustdoc and Clippy reject warnings, including missing public documentation and pedantic Clippy checks.
- Publishing to crates.io remains disabled; no release step runs.
