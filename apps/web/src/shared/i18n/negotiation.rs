//! Choosing a language for a request whose URL names none. Server only.

use crate::i18n::Locale;

impl Locale {
    /// Picks the language for a visitor who did not name one in the URL: the
    /// one they chose before (cookie), else the browser's preference, else
    /// [`Locale::FALLBACK`].
    pub(crate) fn negotiate(cookie_header: Option<&str>, accept_language: Option<&str>) -> Self {
        cookie_header
            .and_then(chosen)
            .or_else(|| accept_language.and_then(preferred))
            .unwrap_or(Self::FALLBACK)
    }
}

/// The language stored in the `lang` cookie of a `Cookie` header.
fn chosen(cookie_header: &str) -> Option<Locale> {
    cookie_header
        .split(';')
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(name, _)| *name == Locale::COOKIE)
        .and_then(|(_, value)| Locale::from_code(value))
}

/// The supported language with the highest quality in an `Accept-Language`
/// header; the first one listed wins a tie.
fn preferred(accept_language: &str) -> Option<Locale> {
    accept_language
        .split(',')
        .filter_map(|item| {
            let mut parameters = item.split(';');
            let lang = Locale::from_code(parameters.next()?)?;
            let quality = parameters
                .find_map(|parameter| parameter.trim().strip_prefix("q="))
                .map_or(Some(1.0), |quality| quality.trim().parse::<f32>().ok())?;
            Some((lang, quality))
        })
        .filter(|(_, quality)| *quality > 0.0)
        .reduce(|best, next| if next.1 > best.1 { next } else { best })
        .map(|(lang, _)| lang)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn negotiate_prefers_the_remembered_choice() {
        let lang = Locale::negotiate(Some("theme=dark; lang=fr"), Some("en-US,en;q=0.9"));
        assert_eq!(lang, Locale::fr);
    }

    #[test]
    fn negotiate_ignores_an_unknown_remembered_language() {
        let lang = Locale::negotiate(Some("lang=de"), Some("fr-FR,fr;q=0.9"));
        assert_eq!(lang, Locale::fr);
    }

    #[test]
    fn negotiate_follows_the_browser_quality_values() {
        let lang = Locale::negotiate(None, Some("de-DE,de;q=0.9,en;q=0.5,fr;q=0.7"));
        assert_eq!(lang, Locale::fr);
    }

    #[test]
    fn negotiate_keeps_the_first_language_on_a_tie() {
        assert_eq!(Locale::negotiate(None, Some("en, fr")), Locale::en);
        assert_eq!(Locale::negotiate(None, Some("fr, en")), Locale::fr);
    }

    #[test]
    fn negotiate_skips_refused_languages() {
        assert_eq!(
            Locale::negotiate(None, Some("fr;q=0, en;q=0.1")),
            Locale::en
        );
    }

    #[test]
    fn negotiate_falls_back_when_nothing_matches() {
        assert_eq!(Locale::negotiate(None, None), Locale::FALLBACK);
        assert_eq!(
            Locale::negotiate(Some(""), Some("de, es;q=0.8")),
            Locale::FALLBACK
        );
        assert_eq!(Locale::negotiate(None, Some("fr;q=abc")), Locale::FALLBACK);
    }
}
