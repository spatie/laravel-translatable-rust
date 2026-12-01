//! Persistence, grouped SQL scopes, pagination, and provider integration.

mod common;

use common::{Article, application, article, migrate, persist};
use laravel::Application;
use laravel::config::Env;
use laravel::db::{self, Json};
use spatie_translatable::{
    Comparison, HasTranslations, Translatable, TranslationQuery, json, service_provider,
};

type TestResult<T = ()> = laravel::Result<T>;

#[tokio::test]
async fn translations_survive_orm_updates_and_database_reopen() -> TestResult {
    let directory = tempfile::tempdir()?;
    let url = format!(
        "sqlite://{}?mode=rwc",
        directory.path().join("translations.sqlite").display()
    );
    let settings = Translatable {
        fallback_any: true,
        ..Default::default()
    };
    let id;
    {
        let app = application(&url);
        migrate(&app).await;
        id = app
            .scope(async || -> TestResult<i64> {
                let mut item = article().await?;
                item.translations(&settings)
                    .set_attribute("name", json!({"fr":"premier", "de":"zweite", "kh":"សួរស្តី"}))
                    .await?
                    .set_translation(
                        "other",
                        "en",
                        json!([0, false, {"url":"https://example.com/é"}]),
                    )
                    .await?
                    .set_translation("meta->field", "nl", "nested")
                    .await?
                    .set_translation("meta->deep->field", "nl", "DIEP")
                    .await?;
                let mut loaded = persist(item).await?;
                let t = loaded.translations(&settings).using_locale("it");
                assert_eq!(t.get_attribute("name")?, json!("premier"));
                assert_eq!(t.get_translated_locales("name")?, ["fr", "de", "kh"]);
                assert_eq!(
                    t.get_translation("other", "en", false)?,
                    json!([0, false, {"url":"https://example.com/é"}])
                );
                loaded
                    .translations(&settings)
                    .forget_translation("meta->field", "nl")
                    .await?
                    .forget_translations("name", true)
                    .await?;
                let item = persist(loaded).await?;
                assert_eq!(db::table("migrations").count().await?, 1);
                Ok(item.id)
            })
            .await?;
    }
    let app = application(&url);
    migrate(&app).await;
    app.scope(async || -> TestResult {
        let mut loaded = Article::find_or_fail(id).await?;
        let t = loaded.translations(&settings);
        assert_eq!(t.get_attribute("name")?, json!(null));
        assert!(t.get_translations("meta->field", None)?.is_empty());
        assert_eq!(
            t.get_translation("meta->deep->field", "nl", false)?,
            json!("DIEP")
        );
        assert_eq!(db::table("migrations").count().await?, 1);
        Ok(())
    })
    .await
}

async fn seed() -> TestResult<Vec<i64>> {
    let mut ids = Vec::new();
    for (name, other, slug, meta) in [
        (
            json!({"en":"Blue Book", "ar":"كتاب أزرق", "fr":"ÉCOLE", "pt-BR":"Livro", "zh_Hant":"書"}),
            json!({"en":"Something else"}),
            "included",
            json!({"field":{"en":"Nested blue"}}),
        ),
        (
            json!({"en":"Red Book"}),
            json!({"nl":"Blue Sky"}),
            "other",
            json!(null),
        ),
        (
            json!({"en":null, "nl":"Null Island"}),
            json!(null),
            "included",
            json!(null),
        ),
        (
            json!({"en":"Later BLUE"}),
            json!(null),
            "included",
            json!(null),
        ),
        (json!({"en":""}), json!(null), "included", json!(null)),
        (json!({"en":7}), json!(null), "included", json!(null)),
        (json!({"en":12}), json!(null), "included", json!(null)),
    ] {
        let mut item = article().await?;
        item.update()
            .name(Json(name))
            .other(Json(other))
            .slug(slug)
            .meta(Json(meta))
            .await?;
        ids.push(item.id);
    }
    Ok(ids)
}

#[tokio::test]
async fn grouped_translation_scopes_run_in_sql_before_pagination() -> TestResult {
    let app = application("sqlite::memory:");
    migrate(&app).await;
    app.scope(async || -> TestResult {
        let ids = seed().await?;
        let settings = Translatable::default();
        let rows = Article::query()
            .filter(Article::slug.eq("included"))
            .where_translation_like(&["name", "other"], "bLuE", Some(&["en", "nl"]), &settings)
            .order_by(Article::id)
            .paginate(1)
            .page(2)
            .await?;
        assert_eq!(
            rows.items().iter().map(|row| row.id).collect::<Vec<_>>(),
            [ids[3]]
        );
        assert_eq!(rows.total(), 2);
        Ok(())
    })
    .await
}

#[tokio::test]
async fn comparison_values_do_not_need_to_be_cloneable() -> TestResult {
    struct SearchValue(&'static str);

    impl db::IntoExpr for SearchValue {
        fn into_expr(self) -> db::Expr {
            self.0.into_expr()
        }
    }

    let app = application("sqlite::memory:");
    migrate(&app).await;
    app.scope(async || -> TestResult {
        let ids = seed().await?;
        let rows = Article::query()
            .where_json_contains_locales(
                "name",
                &["nl", "en"],
                SearchValue("Blue Book"),
                Comparison::Equal,
            )
            .get()
            .await?;
        assert_eq!(rows.iter().map(|row| row.id).collect::<Vec<_>>(), [ids[0]]);
        Ok(())
    })
    .await
}

#[tokio::test]
async fn locale_searches_cover_nested_json_nulls_unicode_and_empty_groups() -> TestResult {
    let app = application("sqlite::memory:");
    migrate(&app).await;
    app.scope(async || -> TestResult {
        let ids = seed().await?;
        let mut settings = Translatable::default();
        for (columns, search, locales, expected) in [
            (&["name"][..], "blue", &["en"][..], vec![ids[0], ids[3]]),
            (&["name"], "كتاب", &["en", "ar"], vec![ids[0]]),
            (&["name"], "كتاب", &["en"], vec![]),
            (&["name"], "ÉCO", &["fr"], vec![ids[0]]),
            (&["name"], "éco", &["fr"], vec![]),
            (&["name"], "Livro", &["pt-BR"], vec![ids[0]]),
            (&["name"], "書", &["zh_Hant"], vec![ids[0]]),
            (&["name", "other"], "sky", &["nl"], vec![ids[1]]),
            (&["meta->field"], "nested", &["en"], vec![ids[0]]),
            (&[], "blue", &["en"], vec![]),
            (&["name"], "blue", &[], vec![]),
        ] {
            let rows = Article::query()
                .where_translation_like(columns, search, Some(locales), &settings)
                .order_by(Article::id)
                .get()
                .await?;
            assert_eq!(
                rows.iter().map(|row| row.id).collect::<Vec<_>>(),
                expected,
                "{columns:?} {search} {locales:?}"
            );
        }
        assert_eq!(
            Article::query()
                .where_locale("name", "en")
                .get()
                .await?
                .len(),
            6
        );
        assert_eq!(
            Article::query()
                .where_locales("name", &["ar", "nl"])
                .get()
                .await?
                .len(),
            2
        );
        assert!(
            Article::query()
                .where_translation_like(&["name"], "كتاب", None, &settings)
                .get()
                .await?
                .is_empty()
        );
        settings.locales(["en", "ar"]);
        assert_eq!(
            Article::query()
                .where_translation_like(&["name"], "كتاب", None, &settings)
                .get()
                .await?
                .len(),
            1
        );
        for (comparison, expected) in [
            (Comparison::Equal, vec![ids[5]]),
            (Comparison::NotEqual, vec![ids[6]]),
            (Comparison::Less, vec![]),
            (Comparison::LessOrEqual, vec![ids[5]]),
            (Comparison::Greater, vec![ids[6]]),
            (Comparison::GreaterOrEqual, vec![ids[5], ids[6]]),
        ] {
            let rows = Article::query()
                .filter(Article::id.is_in([ids[5], ids[6]]))
                .where_json_contains_locales("name", &["en", "missing"], 7_i64, comparison)
                .order_by(Article::id)
                .get()
                .await?;
            assert_eq!(rows.iter().map(|row| row.id).collect::<Vec<_>>(), expected);
        }
        let rows = Article::query()
            .where_json_contains_locale("name", "fr", "ÉCOLE", Comparison::Equal)
            .get()
            .await?;
        assert_eq!(rows[0].id, ids[0]);
        for (comparison, expected) in [
            (Comparison::Like, vec![]),
            (Comparison::LikeInsensitive, vec![ids[0], ids[3]]),
        ] {
            let rows = Article::query()
                .where_json_contains_locale("name", "en", "%blue%", comparison)
                .order_by(Article::id)
                .get()
                .await?;
            assert_eq!(rows.iter().map(|row| row.id).collect::<Vec<_>>(), expected);
        }
        Ok(())
    })
    .await
}

#[tokio::test]
async fn values_are_bound_and_invalid_identifiers_cannot_execute_sql() -> TestResult {
    let app = application("sqlite::memory:");
    migrate(&app).await;
    app.scope(async || -> TestResult {
        let mut item = article().await?;
        item.update()
            .name(Json(json!({"en":"Reader's Book"})))
            .await?;
        let settings = Translatable::default();
        assert_eq!(
            Article::query()
                .where_translation_like(&["name"], "reader's", Some(&["en"]), &settings)
                .get()
                .await?
                .len(),
            1
        );
        assert!(
            Article::query()
                .where_translation_like(&["name"], "' OR 1=1 --", Some(&["en"]), &settings)
                .get()
                .await?
                .is_empty()
        );
        assert!(
            Article::query()
                .where_locale("name); DROP TABLE articles; --", "en")
                .get()
                .await
                .is_err()
        );
        assert!(
            Article::query()
                .where_locale("name", "' OR 1=1 --")
                .get()
                .await
                .is_err()
        );
        assert_eq!(Article::all().await?.len(), 1);
        Ok(())
    })
    .await
}

#[tokio::test]
async fn provider_uses_typed_config_and_applications_do_not_share_locale() -> TestResult {
    let app = Application::configure()
        .replace_env(Env::default())
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_config(|config, _| {
            config.set(Translatable {
                locale: "nl".into(),
                app_fallback_locale: Some("fr".into()),
                fallback_any: true,
                locales: vec!["ar".into(), "nl".into()],
                ..Default::default()
            });
        })
        .create();
    let settings = app.resolve::<Translatable>().await;
    assert_eq!(settings.locale, "nl");
    assert_eq!(settings.app_fallback_locale.as_deref(), Some("fr"));
    assert!(settings.fallback_any);
    assert_eq!(settings.locales, ["ar", "nl"]);
    let mut request_settings = (*settings).clone();
    request_settings.locale = "ar".into();
    assert_eq!(request_settings.locale, "ar");
    assert_eq!(app.resolve::<Translatable>().await.locale, "nl");
    let other = Application::configure()
        .replace_env(Env::default())
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .create();
    assert_eq!(other.resolve::<Translatable>().await.locale, "en");
    Ok(())
}
