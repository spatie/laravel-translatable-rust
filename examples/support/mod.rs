use laravel::db::Json;
use laravel::model::model;
use spatie_translatable::{Error, HasTranslations, Result, Value};

#[path = "../migrations/2026_11_30_000000_create_news_items.rs"]
mod news_migration;

#[model]
pub struct NewsItem {
    pub id: i64,
    pub name: Json<Value>,
    pub meta: Json<Value>,
}

impl HasTranslations for NewsItem {
    const TRANSLATABLE: &'static [&'static str] = &["name", "meta->description"];

    fn translation_attribute(&self, column: &str) -> Option<&Value> {
        match column {
            "name" => Some(&self.name.0),
            "meta" => Some(&self.meta.0),
            _ => None,
        }
    }

    fn translation_attribute_mut(&mut self, column: &str) -> Result<&mut Value> {
        match column {
            "name" => Ok(&mut self.name.0),
            "meta" => Ok(&mut self.meta.0),
            _ => Err(Error::UnknownColumn(column.into())),
        }
    }
}

pub async fn application() -> laravel::Application {
    use laravel::config::{Env, database::ConnectionConfig};
    use laravel::testing::MakesConsoleRequests;

    let app = laravel::Application::configure()
        .replace_env(Env::default())
        .with_config(|config, _| {
            let mut connection = ConnectionConfig::new("sqlite::memory:");
            connection.max_connections = 1;
            config.database.default = "app".into();
            config.database.add_connection("app", connection);
        })
        .with_migrations(news_migration::migrations())
        .create();
    app.command("migrate --force").await.assert_successful();
    app
}
