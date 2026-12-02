---
title: Requirements
weight: 3
---

The spatie-laravel-translatable package requires **Rust 1.99+** and uses edition **2024**.

This package depends on `laravel-rust` 0.1.4 or a later compatible patch. Select SQLite, MySQL, or PostgreSQL in your application; no database driver is enabled by default. Models use the native `Json<Value>` cast and migrations create JSON columns. SQLite builds need a C compiler. Install the package from crates.io as shown in [Installation & setup](installation-setup.md).
