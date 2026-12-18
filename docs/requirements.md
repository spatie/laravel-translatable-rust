---
title: Requirements
weight: 3
---

The spatie-laravel-translatable package requires **Rust 1.99+** and uses edition **2024**.

This package depends on `laravel-rust` >=0.3.0, <1.0 and Package Tools 0.1.10 or later. Select SQLite, MySQL, or PostgreSQL in your application; no database driver is enabled by default. Models use the native `Json<Value>` cast and migrations create JSON columns. SQLite builds need a C compiler. Install the package from crates.io as shown in [Installation & setup](installation-setup.md).
