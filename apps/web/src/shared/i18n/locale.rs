//! What the site adds to the [`Locale`] `leptos_i18n` generates: its place in
//! URLs, its cookie and its names.

use crate::i18n::{I18nLocaleTrait, Locale};

/// Every public page exists in both languages.
impl Locale {
    /// In the order of the language menu.
    pub(crate) const ALL: [Self; 2] = [Self::fr, Self::en];

    /// The language of visitors whose browser asks for neither French nor
    /// English: recruiters read English everywhere.
    pub(crate) const FALLBACK: Self = Self::en;

    /// Name of the cookie that remembers the language a visitor chose:
    /// written by the browser, read by the server.
    #[cfg(any(feature = "ssr", feature = "hydrate", test))]
    pub(crate) const COOKIE: &str = "lang";

    /// ISO 639-1 code, used in URLs and in the `lang` attribute.
    pub(crate) fn code(self) -> &'static str {
        I18nLocaleTrait::as_str(self)
    }

    /// Parses a language code or tag (`fr`, `EN`, `fr-CA`), ignoring the region.
    pub(crate) fn from_code(code: &str) -> Option<Self> {
        let primary = code.split(['-', '_']).next()?.trim();
        Self::ALL
            .into_iter()
            .find(|lang| lang.code().eq_ignore_ascii_case(primary))
    }

    /// The language named in its own language, as the language menu shows it.
    pub(crate) fn native_name(self) -> &'static str {
        match self {
            Self::fr => "Français",
            Self::en => "English",
        }
    }

    /// Open Graph locale of the pages written in this language.
    pub(crate) fn og_locale(self) -> &'static str {
        match self {
            Self::fr => "fr_FR",
            Self::en => "en_US",
        }
    }

    /// The language a path starts with: `/fr/…` is French.
    pub(crate) fn from_path(path: &str) -> Option<Self> {
        let first = path.trim_start_matches('/').split('/').next()?;
        Self::ALL.into_iter().find(|lang| lang.code() == first)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_round_trip() {
        for lang in Locale::ALL {
            assert_eq!(Locale::from_code(lang.code()), Some(lang));
        }
    }

    #[test]
    fn from_code_ignores_case_and_region() {
        assert_eq!(Locale::from_code("FR-ca"), Some(Locale::fr));
        assert_eq!(Locale::from_code("en_GB"), Some(Locale::en));
        assert_eq!(Locale::from_code("de"), None);
        assert_eq!(Locale::from_code(""), None);
    }

    #[test]
    fn from_path_reads_the_first_segment_only() {
        assert_eq!(Locale::from_path("/fr"), Some(Locale::fr));
        assert_eq!(Locale::from_path("/en/projects"), Some(Locale::en));
        assert_eq!(Locale::from_path("/french"), None);
        assert_eq!(Locale::from_path("/blog/fr"), None);
        assert_eq!(Locale::from_path("/"), None);
    }
}
