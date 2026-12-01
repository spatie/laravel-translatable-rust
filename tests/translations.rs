//! Translation reads, mutations, fallbacks, factories, and event delivery.

mod common;

use common::{application, article, migrate, persist};
use laravel::db::Json;
use laravel::event::Event;
use spatie_translatable::{
    Error, HasTranslations, Map, Translatable, TranslationHasBeenSetEvent, Value,
    factory_translations, json,
};
use std::sync::{Arc, Mutex};

type TestResult = laravel::Result<()>;

#[tokio::test]
async fn model_attributes_locale_maps_and_arbitrary_json_round_trip() -> TestResult {
    let app = application("sqlite::memory:");
    migrate(&app).await;
    app.scope(async || -> TestResult {
        let mut item = article().await?;
        let settings = Translatable::default();
        let mut t = item.translations(&settings).using_locale("nl");
        assert_eq!(t.get_attribute("name")?, Value::Null);
        t.set_attribute("name", "hallo")
            .await?
            .set_translation("name", "en", "hello")
            .await?
            .set_translation("name", "kh", "សួរស្តី")
            .await?
            .set_translation("name", "ar", "كتاب/أزرق")
            .await?;
        assert_eq!(t.get_attribute("name")?, json!("hallo"));
        assert_eq!(t.get_translated_locales("name")?, ["nl", "en", "kh", "ar"]);
        assert_eq!(
            Value::Object(t.get_translations("name", Some(&["ar", "nl"]))?),
            json!({"nl":"hallo", "ar":"كتاب/أزرق"})
        );
        assert!(t.get_translations("name", Some(&[]))?.is_empty());
        t.set_attribute("name", json!({"en":"updated", "fr":"bonjour"}))
            .await?;
        assert_eq!(
            t.get_translation_without_fallback("name", "nl")?,
            json!("hallo")
        );
        t.set_locale("fr");
        assert_eq!(t.get_attribute("name")?, json!("bonjour"));
        assert!(t.has_translation("name", None)?);
        t.set_locale("");
        assert_eq!(t.get_locale(), "en");
        for value in [
            json!(0),
            json!(false),
            json!("0"),
            json!(["one", "two"]),
            json!({"a":"b"}),
            json!([]),
        ] {
            t.set_translation("other", "en", value.clone()).await?;
            assert_eq!(t.get_translation("other", "en", true)?, value);
            assert!(t.has_translation("other", Some("en"))?);
        }
        let mut loaded = persist(item).await?;
        assert_eq!(
            loaded
                .translations(&settings)
                .get_translation("name", "kh", false)?,
            json!("សួរស្តី")
        );
        Ok(())
    })
    .await
}

#[tokio::test]
async fn null_and_empty_filtering_preserves_zero_false_arrays_and_objects() -> TestResult {
    let app = application("sqlite::memory:");
    migrate(&app).await;
    app.scope(async || -> TestResult {
        for allow_null in [false, true] {
            for allow_empty in [false, true] {
                let mut item = article().await?;
                item.update().name(Json(json!({"nil":null,"blank":"","zero":0,"false":false,"text":"0","list":[],"object":{}}))).await?;
                let settings = Translatable {
                    allow_null_for_translation: allow_null,
                    allow_empty_string_for_translation: allow_empty,
                    ..Default::default()
                };
                let t = item.translations(&settings);
                let values = t.get_translations("name", None)?;
                assert_eq!(values.contains_key("nil"), allow_null);
                assert_eq!(values.contains_key("blank"), allow_empty);
                assert_eq!(values.len(), 5 + usize::from(allow_null) + usize::from(allow_empty));
                assert!(!t.has_translation("name", Some("nil"))?);
                assert_eq!(t.get_translation_without_fallback("name", "absent")?, if allow_null { Value::Null } else { json!("") });
                assert!(t.model().name.0.get("nil").is_some());
            }
        }
        Ok(())
    }).await
}

#[tokio::test]
async fn fallback_precedence_callback_any_order_and_opt_out_are_distinct() -> TestResult {
    let app = application("sqlite::memory:");
    migrate(&app).await;
    app.scope(async || -> TestResult {
        let mut item = article().await?;
        item.update()
            .name(Json(
                json!({"fr":"first", "de":"second", "en":"app", "nl":"package"}),
            ))
            .await?;
        let mut settings = Translatable {
            fallback_any: true,
            fallback_locale: Some("nl".into()),
            ..Default::default()
        };
        assert_eq!(
            item.translations(&settings)
                .get_translation_with_fallback("name", "it")?,
            json!("package")
        );
        item.slug = "fallback:fr".into();
        assert_eq!(
            item.translations(&settings)
                .get_translation_with_fallback("name", "it")?,
            json!("first")
        );
        item.slug = "no-fallback".into();
        assert_eq!(
            item.translations(&settings)
                .using_locale("it")
                .get_attribute("name")?,
            json!("")
        );
        item.slug.clear();
        settings.fallback_locale = None;
        assert_eq!(
            item.translations(&settings)
                .get_translation_with_fallback("name", "it")?,
            json!("app")
        );
        settings.app_fallback_locale = None;
        assert_eq!(
            item.translations(&settings)
                .get_translation_with_fallback("name", "it")?,
            json!("first")
        );
        settings.fallback_any = false;
        assert_eq!(
            item.translations(&settings)
                .get_translation_with_fallback("name", "it")?,
            json!("")
        );
        settings.fallback_any = true;
        settings.missing_key_callback = Some(Arc::new(|missing| {
            assert_eq!(missing.locale, "it");
            assert_eq!(missing.fallback_locale, "fr");
            assert_eq!(missing.fallback_translation, &json!("first"));
            Ok(Some("callback".into()))
        }));
        assert_eq!(
            item.translations(&settings)
                .get_translation_with_fallback("name", "it")?,
            json!("callback")
        );
        settings.missing_key_callback = Some(Arc::new(|_| {
            Err(Error::UnknownColumn("callback failure".into()))
        }));
        assert_eq!(
            item.translations(&settings)
                .get_translation_with_fallback("name", "it")?,
            json!("first")
        );
        Ok(())
    })
    .await
}

#[tokio::test]
async fn nested_setters_accessors_removal_and_serialization_preserve_siblings() -> TestResult {
    let app = application("sqlite::memory:");
    migrate(&app).await;
    app.scope(async || -> TestResult {
        let mut item = article().await?;
        item.update().meta(Json(json!({"sibling":17}))).await?;
        let settings = Translatable::default();
        let mut t = item.translations(&settings);
        t.set_translation("name", "en", "one")
            .await?
            .set_translation("derived", "en", "prefix")
            .await?
            .set_translation("mutated", "nl", "two")
            .await?
            .set_translation("meta->field", "en", "nested")
            .await?
            .set_translation("meta->deep->field", "en", "DEEP")
            .await?;
        assert_eq!(t.model().slug, "en");
        assert_eq!(
            t.get_translation("derived", "en", false)?,
            json!("prefix one")
        );
        assert_eq!(
            t.get_translation("mutated", "nl", false)?,
            json!("read two!")
        );
        assert_eq!(t.model().meta.0["deep"]["field"]["en"], json!("deep"));
        assert_eq!(t.to_array()?["meta"]["deep"]["field"]["en"], json!("DEEP"));
        assert_eq!(t.to_localized_array()?["name"], json!("one"));
        t.replace_translations("name", json!({"nl":"nieuw"}).as_object().unwrap().clone())
            .await?;
        assert!(!t.has_translation("name", Some("en"))?);
        t.forget_translation("meta->field", "en").await?;
        assert_eq!(t.model().meta.0["field"], json!({}));
        assert_eq!(t.model().meta.0["sibling"], json!(17));
        t.forget_translations("meta->deep->field", true).await?;
        assert_eq!(t.model().meta.0["deep"]["field"], Value::Null);
        t.forget_all_translations("nl").await?;
        assert!(t.get_translations("name", None)?.is_empty());
        persist(item).await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn framework_listeners_receive_stored_values_and_replayed_removal_events() -> TestResult {
    let app = application("sqlite::memory:");
    migrate(&app).await;
    let received = Arc::new(Mutex::new(Vec::new()));
    let changes = Arc::clone(&received);
    let listener_app = laravel::Application::configure()
        .replace_env(laravel::config::Env::default())
        .with_events(move |events, _| {
            events.listen(move |event: Event<TranslationHasBeenSetEvent>| {
                let changes = Arc::clone(&changes);
                async move {
                    changes.lock().unwrap().push((*event).clone());
                }
            });
        })
        .create();
    let mut item = app.scope(async || article().await).await?;
    listener_app
        .scope(async || -> TestResult {
            let settings = Translatable::default();
            let mut t = item.translations(&settings);
            t.set_translation("mutated", "en", "one")
                .await?
                .set_translation("mutated", "en", "two")
                .await?
                .set_translation("mutated", "nl", "drie")
                .await?
                .forget_translation("mutated", "en")
                .await?
                .set_translations("mutated", Map::new())
                .await?;
            let changes = received.lock().unwrap();
            assert_eq!(changes.len(), 4);
            assert_eq!(changes[0].old_value, json!(""));
            assert_eq!(changes[0].new_value, json!("one!"));
            assert_eq!(changes[0].model["mutated"]["en"], json!("one!"));
            assert_eq!(changes[1].old_value, json!("one!"));
            assert_eq!(changes[3].new_value, json!("drie!!"));
            Ok(())
        })
        .await
}

#[tokio::test]
async fn real_dispatcher_propagates_listener_failure_without_persisting() -> TestResult {
    let app = application("sqlite::memory:");
    migrate(&app).await;
    let mut item = app.scope(async || article().await).await?;
    let listener_app = laravel::Application::configure()
        .replace_env(laravel::config::Env::default())
        .with_events(|events, _| {
            events.listen(|_: Event<TranslationHasBeenSetEvent>| async {
                Err::<(), _>(laravel::Error::msg("listener failed"))
            });
        })
        .create();
    listener_app
        .scope(async || -> TestResult {
            let settings = Translatable::default();
            let mut t = item.translations(&settings);
            assert!(t.set_translation("name", "en", "changed").await.is_err());
            assert_eq!(t.get_attribute("name")?, json!("changed"));
            Ok(())
        })
        .await?;
    app.scope(async || -> TestResult {
        item.refresh().await?;
        assert_eq!(item.name.0, Value::Null);
        Ok(())
    })
    .await
}

#[tokio::test]
async fn real_transactions_commit_translations_and_discard_rolled_back_events() -> TestResult {
    let received = Arc::new(Mutex::new(Vec::new()));
    let changes = Arc::clone(&received);
    let app = laravel::Application::configure()
        .replace_env(laravel::config::Env::default())
        .with_config(|config, _| {
            let mut connection =
                laravel::config::database::ConnectionConfig::new("sqlite::memory:");
            connection.max_connections = 1;
            config.database.add_connection("sqlite", connection);
            config.database.default = "sqlite".into();
        })
        .with_migrations(common::migrations())
        .with_events(move |events, _| {
            events.listen(move |event: Event<TranslationHasBeenSetEvent>| {
                let changes = Arc::clone(&changes);
                async move {
                    changes.lock().unwrap().push(event.new_value.clone());
                }
            });
        })
        .create();
    migrate(&app).await;
    app.scope(async || -> TestResult {
        let settings = Translatable::default();
        for commit in [true, false] {
            let previous_events = received.lock().unwrap().len();
            let result = laravel::db::transaction(async |_| {
                let mut stored = article().await?;
                let mut draft = stored.clone();
                draft
                    .translations(&settings)
                    .set_translation("name", "en", "committed")
                    .await?;
                stored.update().name(draft.name).await?;
                assert_eq!(received.lock().unwrap().len(), previous_events);
                if commit {
                    Ok(())
                } else {
                    Err(laravel::Error::msg("roll back"))
                }
            })
            .await;
            assert_eq!(result.is_ok(), commit);
            assert_eq!(*received.lock().unwrap(), vec![json!("committed")]);
            let rows = common::Article::all().await?;
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].name.0, json!({"en":"committed"}));
        }
        Ok(())
    })
    .await
}

#[tokio::test]
async fn guards_reject_invalid_attributes_and_malformed_nested_maps() -> TestResult {
    let app = application("sqlite::memory:");
    migrate(&app).await;
    app.scope(async || -> TestResult {
        let mut item = article().await?;
        let settings = Translatable::default();
        let mut t = item.translations(&settings);
        assert_eq!(
            t.get_translatable_attributes(),
            [
                "name",
                "other",
                "mutated",
                "derived",
                "meta->field",
                "meta->deep->field"
            ]
        );
        assert!(matches!(
            t.get_translations("unknown", None),
            Err(Error::AttributeIsNotTranslatable { .. })
        ));
        assert!(matches!(
            t.set_attribute("unknown", "x").await,
            Err(Error::UnknownColumn(_))
        ));
        for malformed in [
            json!("not json"),
            json!(17),
            json!(false),
            json!(["not empty"]),
        ] {
            t.model_mut().meta = Json(malformed.clone());
            assert!(matches!(
                t.get_translations("meta->field", None),
                Err(Error::InvalidTranslations(_))
            ));
            assert!(matches!(
                t.set_translation("meta->field", "en", "value").await,
                Err(Error::InvalidTranslations(_))
            ));
            assert_eq!(t.model().meta.0, malformed);
        }
        Ok(())
    })
    .await
}

/// Factory supplying localized values through the native create builder.
#[laravel::model::factory(common::Article)]
pub struct ArticleFactory;

impl ArticleFactory {
    fn definition(
        _: &mut laravel::model::Faker,
    ) -> impl laravel::model::IntoCreate<common::Article> {
        let name = factory_translations(&["en", "nl"], json!(["Hello", "Hallo"])).unwrap();
        common::Article::create()
            .name(Json(json!(name)))
            .other(Json(Value::Null))
            .mutated(Json(Value::Null))
            .derived(Json(Value::Null))
            .meta(Json(Value::Null))
            .slug("factory")
    }
}

#[tokio::test]
async fn factory_locale_values_persist_through_real_factory_and_reject_different_lengths()
-> TestResult {
    assert_eq!(
        Value::Object(factory_translations(
            &["en", "nl"],
            json!(["Hello", "Hallo"])
        )?),
        json!({"en":"Hello", "nl":"Hallo"})
    );
    assert_eq!(
        Value::Object(factory_translations(
            &["en", "nl"],
            json!({"url":"https://example.com"})
        )?),
        json!({"en":{"url":"https://example.com"}, "nl":{"url":"https://example.com"}})
    );
    assert!(matches!(
        factory_translations(&["en"], json!(["one", "two"])),
        Err(Error::FactoryLengthMismatch {
            locales: 1,
            values: 2
        })
    ));
    let app = application("sqlite::memory:");
    migrate(&app).await;
    app.scope(async || -> TestResult {
        let item = common::Article::factory().create().await?;
        let mut loaded = common::Article::find_or_fail(item.id).await?;
        assert_eq!(loaded.name.0, json!({"en":"Hello", "nl":"Hallo"}));
        assert_eq!(
            loaded
                .translations(&Translatable::default())
                .using_locale("nl")
                .get_attribute("name")?,
            json!("Hallo")
        );
        Ok(())
    })
    .await
}
