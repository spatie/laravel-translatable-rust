---
title: Querying translations
weight: 5
---

`TranslationQuery` extends the real framework's `db::Builder<M>`. Scopes consume and return the builder, so filters run in SQL before pagination. There is no package-owned query object or in-memory post-filter.

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
use spatie_translatable::{Comparison, Translatable, TranslationQuery};
# #[tokio::main]
# async fn main() -> laravel::Result<()> {
# let app = support::application().await;
# app.scope(async || -> laravel::Result<()> {
# let item = NewsItem::create().name(laravel::db::Json(serde_json::json!({"en":"Hello"}))).meta(laravel::db::Json(serde_json::json!({}))).await?;
let settings = Translatable::default();
let english = NewsItem::query().where_locale("name", "en").get().await?;
let either = NewsItem::query().where_locales("name", &["en", "nl"]).get().await?;
let matching = NewsItem::query()
    .where_json_contains_locale("name", "en", "Hello", Comparison::Equal)
    .get().await?;
let page = NewsItem::query()
    .where_translation_like(&["name", "meta->description"], "book", Some(&["en", "nl"]), &settings)
    .order_by(NewsItem::id).paginate(10).page(2).await?;
# assert_eq!(english.len(), 1);
# assert_eq!(either.len(), 1);
# assert_eq!(matching[0].id, item.id);
# assert!(page.items().is_empty());
# Ok(()) }).await }
```

- `where_locale` checks for a non-null raw JSON value, independently of read-side empty-string filtering.
- Multi-locale scopes OR their locales within one group. Separate calls AND their groups.
- Empty columns or locales match no rows.

- Comparisons accept native `IntoExpr` values such as `&str`, `i64`, and `bool`, not JSON-encoded strings. Values do not need to implement `Clone`. Numeric ordering stays numeric.
- `Comparison::Like` uses the framework's case-sensitive matcher; `LikeInsensitive` uses its ordinary `like` matcher.
- Search uses the latter with `%search%`; supplied `%` and `_` retain SQL LIKE wildcard meaning.
- With no explicit locales, search uses `settings.locales`, or `settings.locale` when that list is empty.

The framework validates identifiers and binds comparison/search values. Its JSON path syntax uses `->` and array selectors, so query locales must be application-approved language tags, not arbitrary object keys with path syntax. Ordinary tags such as `en`, `pt-BR`, and `zh_Hant` are supported. SQLite LIKE ignores ASCII case only; non-ASCII case must match. SQLite is the verified backend.
