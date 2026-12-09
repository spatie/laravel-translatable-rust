#![allow(dead_code)]

use laravel::Application;
use laravel::config::{Env, database::ConnectionConfig};
use laravel::db::{self, Json};
use laravel::model::model;
use laravel::testing::MakesConsoleRequests;
use spatie_translatable::{Error, HasTranslations, Result, Translatable, Value, json};

#[path = "../migrations/2026_11_30_000000_create_articles.rs"]
mod article_migration;

#[model]
pub struct Article {
    pub id: i64,
    pub name: Json<Value>,
    pub other: Json<Value>,
    pub mutated: Json<Value>,
    pub derived: Json<Value>,
    pub meta: Json<Value>,
    pub slug: String,
}

impl HasTranslations for Article {
    const TRANSLATABLE: &'static [&'static str] = &["name", "other", "mutated", "derived"];
    const ADDITIONAL_TRANSLATABLE: &'static [&'static str] =
        &["name", "meta->field", "meta->deep->field"];

    fn translation_attribute(&self, column: &str) -> Option<&Value> {
        match column {
            "name" => Some(&self.name.0),
            "other" => Some(&self.other.0),
            "mutated" => Some(&self.mutated.0),
            "derived" => Some(&self.derived.0),
            "meta" => Some(&self.meta.0),
            _ => None,
        }
    }

    fn translation_attribute_mut(&mut self, column: &str) -> Result<&mut Value> {
        match column {
            "name" => Ok(&mut self.name.0),
            "other" => Ok(&mut self.other.0),
            "mutated" => Ok(&mut self.mutated.0),
            "derived" => Ok(&mut self.derived.0),
            "meta" => Ok(&mut self.meta.0),
            _ => Err(Error::UnknownColumn(column.into())),
        }
    }

    fn get_fallback_locale(&self) -> Option<&str> {
        self.slug.strip_prefix("fallback:")
    }

    fn use_fallback_locale(&self) -> bool {
        self.slug != "no-fallback"
    }

    fn mutate_translation(
        &mut self,
        key: &str,
        locale: &str,
        value: Value,
        _settings: &Translatable,
    ) -> Result<Value> {
        match key {
            "mutated" => Ok(json!(format!("{}!", value.as_str().unwrap()))),
            "derived" => {
                self.slug = locale.into();
                Ok(json!(format!(
                    "{} {}",
                    value.as_str().unwrap(),
                    self.name.0[locale].as_str().unwrap_or_default()
                )))
            }
            "meta->deep->field" => Ok(json!(value.as_str().unwrap().to_lowercase())),
            _ => Ok(value),
        }
    }

    fn access_translation(&self, key: &str, value: Value) -> Result<Value> {
        match key {
            "mutated" => Ok(json!(format!(
                "read {}",
                value.as_str().unwrap_or_default()
            ))),
            "meta->deep->field" => Ok(json!(value.as_str().unwrap_or_default().to_uppercase())),
            _ => Ok(value),
        }
    }
}

pub fn application(url: &str) -> Application {
    let url = url.to_owned();
    Application::configure()
        .replace_env(Env::default())
        .with_config(move |config, _| {
            let mut connection = ConnectionConfig::new(url);
            connection.max_connections = 1;
            config.database.default = "test".into();
            config.database.add_connection("test", connection);
        })
        .with_migrations(migrations())
        .create()
}

pub fn migrations() -> db::Migrations {
    article_migration::migrations()
}

pub async fn migrate(app: &Application) {
    app.command("migrate --force").await.assert_successful();
}

pub async fn article() -> laravel::Result<Article> {
    Article::create()
        .name(Json(Value::Null))
        .other(Json(Value::Null))
        .mutated(Json(Value::Null))
        .derived(Json(Value::Null))
        .meta(Json(Value::Null))
        .slug("included")
        .await
}

/// Persist the edited columns with the real ORM update builder, not a package repository.
pub async fn persist(edited: Article) -> laravel::Result<Article> {
    let mut stored = Article::find_or_fail(edited.id).await?;
    stored
        .update()
        .name(edited.name)
        .other(edited.other)
        .mutated(edited.mutated)
        .derived(edited.derived)
        .meta(edited.meta)
        .slug(edited.slug)
        .await?;
    Ok(stored)
}
