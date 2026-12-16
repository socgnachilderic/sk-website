use serde::{Deserialize, Serialize};

use super::messages::{EN, FR, Messages};

/// A language the site is written in. Every public page exists in both.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub(crate) enum Lang {
    Fr,
    En,
}

impl Lang {
    pub(crate) const ALL: [Self; 2] = [Self::Fr, Self::En];

    /// The language of visitors whose browser asks for neither French nor
    /// English: recruiters read English everywhere.
    pub(crate) const FALLBACK: Self = Self::En;

    /// Name of the cookie that remembers the language a visitor chose:
    /// written by the browser, read by the server.
    #[cfg(any(feature = "ssr", feature = "hydrate", test))]
    pub(crate) const COOKIE: &str = "lang";

    /// ISO 639-1 code, used in URLs and in the `lang` attribute.
    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::Fr => "fr",
            Self::En => "en",
        }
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
            Self::Fr => "Français",
            Self::En => "English",
        }
    }

    /// Open Graph locale of the pages written in this language.
    pub(crate) fn locale(self) -> &'static str {
        match self {
            Self::Fr => "fr_FR",
            Self::En => "en_US",
        }
    }

    pub(crate) fn messages(self) -> &'static Messages {
        match self {
            Self::Fr => &FR,
            Self::En => &EN,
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
        for lang in Lang::ALL {
            assert_eq!(Lang::from_code(lang.code()), Some(lang));
        }
    }

    #[test]
    fn from_code_ignores_case_and_region() {
        assert_eq!(Lang::from_code("FR-ca"), Some(Lang::Fr));
        assert_eq!(Lang::from_code("en_GB"), Some(Lang::En));
        assert_eq!(Lang::from_code("de"), None);
        assert_eq!(Lang::from_code(""), None);
    }

    #[test]
    fn from_path_reads_the_first_segment_only() {
        assert_eq!(Lang::from_path("/fr"), Some(Lang::Fr));
        assert_eq!(Lang::from_path("/en/projects"), Some(Lang::En));
        assert_eq!(Lang::from_path("/french"), None);
        assert_eq!(Lang::from_path("/blog/fr"), None);
        assert_eq!(Lang::from_path("/"), None);
    }
}
