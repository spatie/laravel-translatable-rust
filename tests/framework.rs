//! Native test harness, event fakes, and application-owned model integration.

mod common;

use laravel::{
    Application,
    config::{Env, database::ConnectionConfig},
    db::{Json, sqlx::sqlite::SqliteConnectOptions},
    event,
};
use spatie_translatable::{HasTranslations, Translatable, TranslationHasBeenSetEvent, json};

fn application() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_config(|config, _| {
            config.database.default = "test".into();
            // RefreshDatabase inspects the filename as a URL, including on Windows.
            let filename = std::env::temp_dir()
                .join("translatable-test")
                .to_string_lossy()
                .replace('\\', "/");
            config.database.add_connection(
                "test",
                match std::env::var("TEST_DATABASE_URL") {
                    Ok(url) => ConnectionConfig::new(url),
                    Err(_) => ConnectionConfig::sqlite(
                        SqliteConnectOptions::new()
                            .filename(filename)
                            .in_memory(true),
                    ),
                },
            );
        })
        .with_migrations(common::migrations())
        .refresh_database()
        .create()
}

/// Native factory with a reusable translated state.
#[laravel::model::factory(common::Article)]
pub struct ArticleFactory;

impl ArticleFactory {
    fn definition(
        _fake: &mut laravel::model::Faker,
    ) -> impl laravel::model::IntoCreate<common::Article> {
        common::Article::create()
            .name(Json(json!({"en": "Default"})))
            .other(Json(json!({})))
            .mutated(Json(json!({})))
            .derived(Json(json!({})))
            .meta(Json(json!({})))
            .slug("factory")
    }

    /// Set English and Dutch names before persisting.
    ///
    /// # Errors
    /// Returns a translation-map error if the locale/value lengths differ.
    pub fn bilingual(self) -> spatie_translatable::Result<Self> {
        let names =
            spatie_translatable::factory_translations(&["en", "nl"], json!(["Hello", "Hallo"]))?;
        Ok(self.state(move |article, _| article.name(Json(json!(names)))))
    }
}

#[laravel::test(app = application)]
async fn factory_states_persist_translations_and_native_query_scopes() -> laravel::Result<()> {
    use spatie_translatable::{Comparison, TranslationQuery};

    let item = common::Article::factory().bilingual()?.create().await?;
    common::Article::factory().create().await?;
    let mut loaded = common::Article::query()
        .where_json_contains_locale("name", "nl", "Hallo", Comparison::Equal)
        .sole()
        .await?;
    assert_eq!(loaded.id, item.id);
    assert_eq!(
        loaded
            .translations(&Translatable::default())
            .get_translation("name", "en", false)?,
        json!("Hello")
    );
    assert_eq!(loaded.slug, "factory");
    Ok(())
}

// Ported from EventTest.php and the all-translations/locale tests in TranslatableTest.php.
#[laravel::test(app = application)]
async fn translation_maps_locales_and_events_work_with_native_fakes() -> laravel::Result<()> {
    let events = event::fake().only::<TranslationHasBeenSetEvent>();
    let mut item = common::article().await?;
    let settings = Translatable::default();
    let mut t = item.translations(&settings);
    t.set_translation("name", "nl", "Hallo")
        .await?
        .set_translation("other", "fr", "Bonjour")
        .await?
        .set_translation("name", "en", "Hello")
        .await?;
    events
        .assert_dispatched_times::<TranslationHasBeenSetEvent>(3)
        .assert_dispatched_where::<TranslationHasBeenSetEvent>(|event| {
            event.key == "name"
                && event.locale == "nl"
                && event.old_value == json!("")
                && event.new_value == json!("Hallo")
                && event.model["name"]["nl"] == json!("Hallo")
        });
    assert_eq!(t.locales()?, ["nl", "en", "fr"]);
    let all = t.all_translations(Some(&["nl", "fr"]))?;
    assert_eq!(all["name"], json!({"nl":"Hallo"}));
    assert_eq!(all["other"], json!({"fr":"Bonjour"}));
    assert_eq!(all["meta->field"], json!({}));
    assert_eq!(
        t.all_translations(None)?["name"],
        json!({"nl":"Hallo", "en":"Hello"})
    );
    Ok(())
}

#[laravel::test(app = application)]
async fn null_and_empty_translations_only_prevent_fallback_when_allowed() -> laravel::Result<()> {
    let mut item = common::article().await?;
    item.update()
        .name(Json(json!({"null":null, "empty":"", "en":"Fallback"})))
        .await?;

    for (allow_null, allow_empty) in [(false, false), (true, false), (false, true), (true, true)] {
        let settings = Translatable {
            allow_null_for_translation: allow_null,
            allow_empty_string_for_translation: allow_empty,
            ..Default::default()
        };
        let translations = item.translations(&settings);
        assert_eq!(
            translations.get_translation_with_fallback("name", "null")?,
            if allow_null {
                json!(null)
            } else {
                json!("Fallback")
            }
        );
        assert_eq!(
            translations.get_translation_with_fallback("name", "empty")?,
            if allow_empty {
                json!("")
            } else {
                json!("Fallback")
            }
        );
    }
    Ok(())
}

/// Application model using a non-default database connection.
#[laravel::model::model(table = "articles", connection = "content")]
pub struct CustomArticle {
    /// Primary key.
    pub id: i64,
    /// Translated name.
    pub name: Json<serde_json::Value>,
    /// An ordinary application field.
    pub slug: String,
}

impl HasTranslations for CustomArticle {
    const TRANSLATABLE: &'static [&'static str] = &["name"];

    fn translation_attribute(&self, column: &str) -> Option<&serde_json::Value> {
        (column == "name").then_some(&self.name.0)
    }

    fn translation_attribute_mut(
        &mut self,
        column: &str,
    ) -> spatie_translatable::Result<&mut serde_json::Value> {
        match column {
            "name" => Ok(&mut self.name.0),
            _ => Err(spatie_translatable::Error::UnknownColumn(column.into())),
        }
    }

    fn get_fallback_locale(&self) -> Option<&str> {
        Some("nl")
    }
}

#[laravel::test]
async fn application_models_keep_custom_connections_fields_and_fallbacks() -> laravel::Result<()> {
    let app = Application::configure()
        .replace_env(Env::default())
        .with_config(|config, _| {
            config.database.default = "unused".into();
            config
                .database
                .add_connection("unused", ConnectionConfig::new("sqlite::memory:"));
            config
                .database
                .add_connection("content", ConnectionConfig::new("sqlite::memory:"));
        })
        .create();
    app.scope(async || -> laravel::Result<()> {
        let connection = laravel::db::connection("content")?;
        connection
            .schema()
            .create("articles", |table| {
                table.id();
                table.json("name");
                table.string("slug");
            })
            .await?;
        let mut stored = CustomArticle::create()
            .name(Json(json!({})))
            .slug("custom-field")
            .await?;
        let mut draft = stored.clone();
        draft
            .translations(&Translatable::default())
            .set_translation("name", "nl", "Aangepast")
            .await?;
        stored.update().name(draft.name).await?;
        let mut loaded = CustomArticle::find_or_fail(stored.id).await?;
        assert_eq!(loaded.slug, "custom-field");
        assert_eq!(
            loaded
                .translations(&Translatable::default())
                .get_attribute("name")?,
            json!("Aangepast")
        );
        assert_eq!(connection.table("articles").count().await?, 1);
        assert!(laravel::db::table("articles").count().await.is_err());
        Ok(())
    })
    .await
}
