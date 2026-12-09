use std::hash::{DefaultHasher, Hash, Hasher};

pub fn migrations() -> laravel::db::Migrations {
    let mut build = DefaultHasher::new();
    include_str!("2026_11_30_000000_create_articles.rs").hash(&mut build);
    laravel::db::Migrations::__new(
        build.finish(),
        cfg!(test),
        vec![laravel::db::__Migration::__new(
            "2026_11_30_000000_create_articles",
            laravel::db::__Step::Transaction(|tx| {
                Box::pin(async move {
                    tx.schema()
                        .create("articles", |table| {
                            table.id();
                            for column in ["name", "other", "mutated", "derived", "meta"] {
                                table.json(column);
                            }
                            table.string("slug");
                        })
                        .await
                })
            }),
        )],
    )
}
