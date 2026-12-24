//! The language of a request that reaches the server outside the Leptos
//! application (`/`, the links sent by email, the PDF), resolved as the
//! `leptos_i18n` context resolves an address that names none: the language
//! remembered in its cookie, else the browser's, else the default one.

use axum::http::HeaderMap;
use axum::http::header::{ACCEPT_LANGUAGE, COOKIE};
use leptos_axum::AxumRouteListing;

use crate::i18n::{I18nLocaleTrait, Locale};

/// The visitor's language.
pub(super) fn visitor_language(headers: &HeaderMap) -> Locale {
    let header = |name| headers.get(name).and_then(|value| value.to_str().ok());
    header(COOKIE)
        .and_then(remembered)
        .unwrap_or_else(|| Locale::find_locale(&accepted(header(ACCEPT_LANGUAGE))))
}

/// The language kept in the context's cookie of a `Cookie` header.
fn remembered(cookie_header: &str) -> Option<Locale> {
    cookie_header
        .split(';')
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(name, _)| *name == Locale::COOKIE)
        .and_then(|(_, value)| value.parse().ok())
}

/// The languages of an `Accept-Language` header, in the order the browser
/// prefers them, as `leptos-use` reads them for the context.
fn accepted(accept_language: Option<&str>) -> Vec<&str> {
    accept_language
        .unwrap_or_default()
        .split(',')
        .map(|item| item.split(';').next().unwrap_or(item).trim())
        .filter(|tag| !tag.is_empty())
        .collect()
}

/// The application's routes once per language: the router declares
/// `/{lang}/…`, Axum serves `/fr/…` and `/en/…`, so a file of the site
/// (`/favicon.svg`) is never taken for a language, and an address in another
/// language goes to the not-found page.
pub(super) fn in_each_language(routes: Vec<AxumRouteListing>) -> Vec<AxumRouteListing> {
    routes
        .iter()
        .flat_map(|route| {
            Locale::get_all().iter().map(|lang| {
                AxumRouteListing::new(
                    route.path().replacen("{lang}", lang.as_str(), 1),
                    route.mode().clone(),
                    route.methods(),
                    Vec::new(),
                )
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use axum::http::HeaderValue;

    use super::*;

    fn headers(cookie: Option<&'static str>, accept: Option<&'static str>) -> HeaderMap {
        let mut headers = HeaderMap::new();

        if let Some(cookie) = cookie {
            headers.insert(COOKIE, HeaderValue::from_static(cookie));
        }

        if let Some(accept) = accept {
            headers.insert(ACCEPT_LANGUAGE, HeaderValue::from_static(accept));
        }

        headers
    }

    #[test]
    fn the_remembered_language_comes_first() {
        let lang = visitor_language(&headers(
            Some("theme=dark; lang=fr"),
            Some("en-US,en;q=0.9"),
        ));
        assert_eq!(lang, Locale::fr);
    }

    #[test]
    fn an_unknown_remembered_language_is_ignored() {
        let lang = visitor_language(&headers(Some("lang=de"), Some("fr-FR,fr;q=0.9")));
        assert_eq!(lang, Locale::fr);
    }

    #[test]
    fn the_browser_order_decides() {
        assert_eq!(
            visitor_language(&headers(None, Some("de-DE, fr;q=0.8, en;q=0.5"))),
            Locale::fr
        );
        assert_eq!(
            visitor_language(&headers(None, Some("en-GB, fr"))),
            Locale::en
        );
    }

    #[test]
    fn nothing_known_falls_back_on_the_default_language() {
        assert_eq!(visitor_language(&headers(None, None)), Locale::default());
        assert_eq!(
            visitor_language(&headers(Some(""), Some("de, es;q=0.8"))),
            Locale::default()
        );
    }
}
