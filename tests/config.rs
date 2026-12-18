//! Typed configuration and service-provider behavior.

use laravel::{Application, config::Env};
use spatie_translatable::{Translatable, service_provider};

#[laravel::test]
async fn provider_reads_environment_defaults() {
    let app = Application::configure()
        .replace_env(Env::from_iter([
            ("APP_LOCALE", "nl"),
            ("APP_FALLBACK_LOCALE", "fr"),
            ("TRANSLATABLE_FALLBACK_LOCALE", "de"),
            ("TRANSLATABLE_FALLBACK_ANY", "yes"),
            ("TRANSLATABLE_ALLOW_NULL", "true"),
            ("TRANSLATABLE_ALLOW_EMPTY_STRING", "1"),
            ("TRANSLATABLE_LOCALES", " en, nl, ,fr "),
        ]))
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .create();
    let settings = app.resolve::<Translatable>().await;
    assert_eq!(settings.locale, "nl");
    assert_eq!(settings.app_fallback_locale.as_deref(), Some("fr"));
    assert_eq!(settings.fallback_locale.as_deref(), Some("de"));
    assert!(settings.fallback_any);
    assert!(settings.allow_null_for_translation);
    assert!(settings.allow_empty_string_for_translation);
    assert_eq!(settings.locales, ["en", "nl", "fr"]);
}

#[test]
fn provider_rejects_invalid_boolean_options() {
    let error = Application::configure()
        .replace_env(Env::from_iter([("TRANSLATABLE_ALLOW_NULL", "maybe")]))
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .try_create()
        .unwrap_err();
    assert!(error.to_string().contains("TRANSLATABLE_ALLOW_NULL"));
}

#[laravel::test]
async fn provider_preserves_existing_sections() {
    struct ApplicationLocales;

    let app = Application::configure()
        .replace_env(Env::from_iter([("APP_LOCALE", "de")]))
        .with_providers(|providers| {
            providers.add(
                spatie_package_tools::Package::<ApplicationLocales>::new("application-locales")
                    .config(|config, _| {
                        config.set(Translatable {
                            locale: "fr".into(),
                            ..Default::default()
                        });
                    }),
            );
            providers.add(service_provider());
        })
        .create();
    assert_eq!(app.resolve::<Translatable>().await.locale, "fr");
}

#[laravel::test]
async fn application_can_override_the_container_binding() {
    let app = Application::configure()
        .replace_env(Env::default())
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_services(|services| {
            services.instance(Translatable {
                locale: "ar".into(),
                ..Default::default()
            });
        })
        .create();
    assert_eq!(app.resolve::<Translatable>().await.locale, "ar");
}
