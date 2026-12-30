use std::{ops::Deref, sync::OnceLock};

use i18n_embed::{
  DesktopLanguageRequester,
  LanguageLoader,
  fluent::{FluentLanguageLoader, fluent_language_loader},
};
use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "locales"]
struct Localizations;

pub struct LazyLoader {
  once: OnceLock<FluentLanguageLoader>,
}

impl LazyLoader {
  const fn new() -> Self {
    Self {
      once: OnceLock::new(),
    }
  }
}

impl Deref for LazyLoader {
  type Target = FluentLanguageLoader;

  fn deref(&self) -> &Self::Target {
    self.once.get_or_init(|| {
      let locales = Localizations;
      let loader = fluent_language_loader!();
      loader
        .load_languages(&locales, &[loader.fallback_language().clone()])
        .unwrap();

      let _ = i18n_embed::select(
        &loader,
        &locales,
        &DesktopLanguageRequester::requested_languages(),
      );

      loader
    })
  }
}

pub static MESSAGES: LazyLoader = LazyLoader::new();

use i18n_embed::unic_langid::LanguageIdentifier;

fn resolve_locale(value: &str) -> Option<LanguageIdentifier> {
  let tag = value.trim().split('.').next()?.replace('_', "-");
  let requested = tag.parse::<LanguageIdentifier>().ok()?;
  MESSAGES
    .available_languages(&Localizations)
    .ok()?
    .into_iter()
    .find(|id| {
      *id == requested
        || (requested.region.is_none() && requested.language == id.language)
    })
}

/// Select translations without modifying the environment of the login session.
pub fn select_locale(value: Option<&str>) -> Option<LanguageIdentifier> {
  let requested = match value {
    None | Some("auto") => DesktopLanguageRequester::requested_languages(),
    Some(value) => vec![resolve_locale(value)?],
  };
  i18n_embed::select(&*MESSAGES, &Localizations, &requested)
    .ok()?
    .into_iter()
    .next()
}

#[cfg(test)]
mod tests {
  #[test]
  fn resolve_configured_locale() {
    for name in ["ru", "ru_RU.UTF-8", "ru-RU"] {
      assert_eq!(super::resolve_locale(name).unwrap().to_string(), "ru-RU");
    }
    assert!(super::resolve_locale("xx-XX").is_none());
  }
}
