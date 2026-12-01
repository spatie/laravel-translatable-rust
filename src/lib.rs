#![doc = include_str!("../README.md")]

mod config;
mod error;
mod factory;
mod model;
mod query;
mod translations;

pub use config::{MissingTranslation, MissingTranslationCallback, Translatable, service_provider};
pub use error::{Error, Result};
pub use factory::factory_translations;
pub use laravel::model::Model;
pub use model::HasTranslations;
pub use query::{Comparison, TranslationQuery};
pub use serde_json::{Map, Value, json};
/// Serialized model attributes, including nested translation maps.
pub type Attributes = Map<String, Value>;
pub use translations::{TranslationHasBeenSetEvent, Translations};

#[cfg(doctest)]
mod guide {
    #[doc = include_str!("../docs/introduction.md")]
    mod introduction {}
    #[doc = include_str!("../docs/installation-setup.md")]
    mod installation {}
    #[doc = include_str!("../docs/basic-usage/getting-and-settings-translations.md")]
    mod getting {}
    #[doc = include_str!("../docs/basic-usage/removing-translations.md")]
    mod removing {}
    #[doc = include_str!("../docs/basic-usage/replacing-translations.md")]
    mod replacing {}
    #[doc = include_str!("../docs/basic-usage/querying-translations.md")]
    mod querying {}
    #[doc = include_str!("../docs/basic-usage/handling-missing-translations.md")]
    mod fallback {}
    #[doc = include_str!("../docs/basic-usage/validating-translations.md")]
    mod validating {}
    #[doc = include_str!("../docs/advanced-usage/usage-with-factories.md")]
    mod factories {}
    #[doc = include_str!("../docs/advanced-usage/customize-the-toarray-method.md")]
    mod serialization {}
    #[doc = include_str!("../docs/advanced-usage/available-events.md")]
    mod events {}
}
