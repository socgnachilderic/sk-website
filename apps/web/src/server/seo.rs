//! Answers for crawlers: the language redirect of `/`, `robots.txt` and the
//! sitemap with the translations of every page.

use std::fmt::Write;

use axum::http::HeaderMap;
use axum::http::header::{ACCEPT_LANGUAGE, CONTENT_TYPE, COOKIE, VARY};
use axum::response::{IntoResponse, Redirect, Response};

use crate::app::routes::Page;
use crate::i18n::Locale;

/// `/` has no language: send the visitor to the home page in the language
/// they chose before, else in their browser's language.
pub(super) async fn language_redirect(headers: HeaderMap) -> Response {
    let header = |name| headers.get(name).and_then(|value| value.to_str().ok());
    let lang = Locale::negotiate(header(COOKIE), header(ACCEPT_LANGUAGE));
    (
        [(VARY, "Accept-Language, Cookie")],
        Redirect::temporary(Page::Home.path(lang)),
    )
        .into_response()
}

/// Crawlers stay out of the server functions, the sign-in links and every
/// private page.
pub(super) fn robots(origin: &str) -> Response {
    (
        [(CONTENT_TYPE, "text/plain; charset=utf-8")],
        robots_txt(origin),
    )
        .into_response()
}

fn robots_txt(origin: &str) -> String {
    let mut body = String::from("User-agent: *\nDisallow: /api/\nDisallow: /admin/\n");
    for page in Page::ALL.into_iter().filter(|page| !page.is_public()) {
        for lang in Locale::ALL {
            _ = writeln!(body, "Disallow: {}", page.path(lang));
        }
    }
    _ = write!(body, "\nSitemap: {origin}/sitemap.xml\n");
    body
}

pub(super) fn sitemap(origin: &str) -> Response {
    (
        [(CONTENT_TYPE, "application/xml; charset=utf-8")],
        sitemap_xml(origin),
    )
        .into_response()
}

/// One `<url>` per page and language, each listing all the translations.
fn sitemap_xml(origin: &str) -> String {
    let mut xml = String::from(concat!(
        r#"<?xml version="1.0" encoding="UTF-8"?>"#,
        "\n",
        r#"<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">"#,
        "\n",
    ));
    for page in Page::ALL.into_iter().filter(|page| page.is_public()) {
        for lang in Locale::ALL {
            _ = writeln!(xml, "  <url>\n    <loc>{origin}{}</loc>", page.path(lang));
            for alternate in Locale::ALL {
                _ = writeln!(
                    xml,
                    r#"    <xhtml:link rel="alternate" hreflang="{}" href="{origin}{}"/>"#,
                    alternate.code(),
                    page.path(alternate)
                );
            }
            _ = writeln!(
                xml,
                r#"    <xhtml:link rel="alternate" hreflang="x-default" href="{origin}/"/>"#
            );
            xml.push_str("  </url>\n");
        }
    }
    xml.push_str("</urlset>\n");
    xml
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sitemap_lists_every_public_page_with_its_translations() {
        let xml = sitemap_xml("https://example.com");
        let public = Page::ALL.iter().filter(|page| page.is_public()).count();
        assert_eq!(xml.matches("<url>").count(), public * Locale::ALL.len());
        assert!(!xml.contains("/admin"));
        assert!(xml.contains("<loc>https://example.com/fr</loc>"));
        assert!(xml.contains(r#"hreflang="en" href="https://example.com/en""#));
        assert!(xml.contains(r#"hreflang="x-default" href="https://example.com/""#));
        assert!(xml.ends_with("</urlset>\n"));
    }

    #[test]
    fn robots_keep_crawlers_out_of_private_pages() {
        let robots = robots_txt("https://example.com");
        for path in [
            "/admin/",
            "/en/admin",
            "/fr/admin/auth/sign-in",
            "/en/admin/auth/setup",
            "/en/admin/account",
            "/fr/admin/availability",
        ] {
            assert!(robots.contains(&format!("Disallow: {path}\n")), "{path}");
        }
        assert!(!robots.contains("Disallow: /fr\n"));
        assert!(robots.ends_with("Sitemap: https://example.com/sitemap.xml\n"));
    }

    #[tokio::test]
    async fn the_root_redirects_to_the_negotiated_language() {
        let mut headers = HeaderMap::new();
        headers.insert(
            ACCEPT_LANGUAGE,
            "fr-FR,fr;q=0.9,en;q=0.8".parse().expect("valid header"),
        );
        let response = language_redirect(headers).await;
        assert_eq!(
            response.status(),
            axum::http::StatusCode::TEMPORARY_REDIRECT
        );
        assert_eq!(response.headers()["location"], "/fr");
        assert_eq!(response.headers()[VARY], "Accept-Language, Cookie");
    }
}
