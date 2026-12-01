/// The result of a translation operation.
pub type Result<T> = std::result::Result<T, Error>;

/// Failures reading, changing, or dispatching model translations.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The model has not declared this attribute as translatable.
    #[error("attribute `{attribute}` is not translatable; expected one of {translatable:?}")]
    AttributeIsNotTranslatable {
        /// The requested attribute, including any nested path.
        attribute: String,
        /// The model's declared translatable attributes.
        translatable: Vec<String>,
    },
    /// A translation path contains a scalar or a nonempty array instead of a map.
    #[error("translations at `{0}` must be a JSON object, an empty array, or null")]
    InvalidTranslations(String),
    /// A factory was given a different number of locales and values.
    #[error("factory locale and value counts differ ({locales} locales, {values} values)")]
    FactoryLengthMismatch {
        /// Number of requested locales.
        locales: usize,
        /// Number of supplied values.
        values: usize,
    },
    /// The framework could not dispatch an event or complete a model operation.
    #[error("{0}")]
    Framework(laravel::Error),
    /// The model does not expose a mutable JSON column with this name.
    #[error("unknown JSON column `{0}`")]
    UnknownColumn(String),
    /// The model's serializer returned something other than an object.
    #[error("models must serialize as objects")]
    InvalidModel,
    /// Serializing the model failed.
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

// The framework accepts all standard errors, so its own Error cannot implement that trait.
impl From<laravel::Error> for Error {
    fn from(error: laravel::Error) -> Self {
        Self::Framework(error)
    }
}
