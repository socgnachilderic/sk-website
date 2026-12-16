//! Choosing a language for a request whose URL names none. Server only.

use super::Lang;

impl Lang {
    /// Picks the language for a visitor who did not name one in the URL: the
    /// one they chose before (cookie), else the browser's preference, else
    /// [`Lang::FALLBACK`].
    pub(crate) fn negotiate(cookie_header: Option<&str>, accept_language: Option<&str>) -> Self {
        cookie_header
            .and_then(chosen)
            .or_else(|| accept_language.and_then(preferred))
            .unwrap_or(Self::FALLBACK)
    }
}

/// The language stored in the `lang` cookie of a `Cookie` header.
fn chosen(cookie_header: &str) -> Option<Lang> {
    cookie_header
        .split(';')
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(name, _)| *name == Lang::COOKIE)
        .and_then(|(_, value)| Lang::from_code(value))
}

/// The supported language with the highest quality in an `Accept-Language`
/// header; the first one listed wins a tie.
fn preferred(accept_language: &str) -> Option<Lang> {
    accept_language
        .split(',')
        .filter_map(|item| {
            let mut parameters = item.split(';');
            let lang = Lang::from_code(parameters.next()?)?;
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
        let lang = Lang::negotiate(Some("theme=dark; lang=fr"), Some("en-US,en;q=0.9"));
        assert_eq!(lang, Lang::Fr);
    }

    #[test]
    fn negotiate_ignores_an_unknown_remembered_language() {
        let lang = Lang::negotiate(Some("lang=de"), Some("fr-FR,fr;q=0.9"));
        assert_eq!(lang, Lang::Fr);
    }

    #[test]
    fn negotiate_follows_the_browser_quality_values() {
        let lang = Lang::negotiate(None, Some("de-DE,de;q=0.9,en;q=0.5,fr;q=0.7"));
        assert_eq!(lang, Lang::Fr);
    }

    #[test]
    fn negotiate_keeps_the_first_language_on_a_tie() {
        assert_eq!(Lang::negotiate(None, Some("en, fr")), Lang::En);
        assert_eq!(Lang::negotiate(None, Some("fr, en")), Lang::Fr);
    }

    #[test]
    fn negotiate_skips_refused_languages() {
        assert_eq!(Lang::negotiate(None, Some("fr;q=0, en;q=0.1")), Lang::En);
    }

    #[test]
    fn negotiate_falls_back_when_nothing_matches() {
        assert_eq!(Lang::negotiate(None, None), Lang::FALLBACK);
        assert_eq!(
            Lang::negotiate(Some(""), Some("de, es;q=0.8")),
            Lang::FALLBACK
        );
        assert_eq!(Lang::negotiate(None, Some("fr;q=abc")), Lang::FALLBACK);
    }
}
