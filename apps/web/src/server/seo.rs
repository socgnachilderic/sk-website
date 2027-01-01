//! Answers for crawlers: the language redirect of `/`, `robots.txt` and the
//! sitemap with the translations of every page.

use std::fmt::Write;

use axum::http::HeaderMap;
use axum::http::header::{CONTENT_TYPE, VARY};
use axum::response::{IntoResponse, Redirect, Response};

use crate::app::routes::{Detail, Page};
use crate::features::blog::Form;
use crate::features::site_pages::WrittenPage;
use crate::i18n::Locale;
use crate::server::AppState;

/// `/` has no language: send the visitor to the home page in the language
/// they chose before, else in their browser's language.
pub(super) async fn language_redirect(headers: HeaderMap) -> Response {
    let lang = super::language::visitor_language(&headers);
    (
        [(VARY, "Accept-Language, Cookie")],
        Redirect::temporary(&Page::Home.path(lang)),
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
    let mut body = String::from(
        "User-agent: *\nDisallow: /api/\nDisallow: /auth/\nDisallow: /presentation/\nDisallow: /client-files/\n",
    );

    for page in Page::ALL
        .into_iter()
        .filter(|page| page.is_told_to_crawlers())
    {
        for lang in Locale::ALL {
            _ = writeln!(body, "Disallow: {}", page.path(lang));
        }
    }

    // What recruiters are invited to read.
    for lang in Locale::ALL {
        _ = writeln!(body, "Disallow: {}", Detail::Presentation.path(lang, ""));
    }

    _ = write!(body, "\nSitemap: {origin}/sitemap.xml\n");
    body
}

/// A page and its address in each language it exists in.
type Addresses = Vec<(Locale, String)>;

/// The sitemap, with the pages the owner published, the published case
/// studies, the technologies they use, the published articles and workshops.
/// When a context cannot be read, the rest is still listed.
pub(super) async fn sitemap(state: AppState) -> Response {
    let mut details = published_details(&state).await.unwrap_or_else(|error| {
        tracing::error!(?error, "cannot list the case studies for the sitemap");
        Vec::new()
    });
    details.extend(published_articles(&state).await.unwrap_or_else(|error| {
        tracing::error!(?error, "cannot list the articles for the sitemap");
        Vec::new()
    }));
    details.extend(published_pages(&state).await.unwrap_or_else(|error| {
        tracing::error!(?error, "cannot list the published pages for the sitemap");
        Vec::new()
    }));
    details.extend(
        published_testimonials(&state)
            .await
            .unwrap_or_else(|error| {
                tracing::error!(?error, "cannot list the testimonials for the sitemap");
                Vec::new()
            }),
    );
    (
        [(CONTENT_TYPE, "application/xml; charset=utf-8")],
        sitemap_xml(state.site().origin(), &details),
    )
        .into_response()
}

/// What a visitor may read of the portfolio: the slugs are the same in
/// every language.
async fn published_details(
    state: &AppState,
) -> Result<Vec<Addresses>, portfolio_application::PortfolioError> {
    use portfolio_application::queries::ListCaseStudies;
    use sk_kernel::{Actor, Language, QueryHandler};

    let list = state
        .portfolio
        .handle(ListCaseStudies {
            actor: Actor::Visitor,
            language: Language::French,
            technology: None,
            kind: None,
        })
        .await?;
    let case_studies = list
        .case_studies
        .into_iter()
        .map(|case_study| (Detail::CaseStudy, case_study.slug));
    let technologies = list
        .technologies
        .into_iter()
        .map(|technology| (Detail::Technology, technology.slug));
    Ok(case_studies
        .chain(technologies)
        .map(|(detail, slug)| {
            Locale::ALL
                .map(|lang| (lang, detail.path(lang, &slug)))
                .to_vec()
        })
        .collect())
}

/// The published articles and workshops, each at its address in every language it is
/// told in.
async fn published_articles(
    state: &AppState,
) -> Result<Vec<Addresses>, blog_application::BlogError> {
    use blog_application::queries::ListArticles;
    use sk_kernel::{Actor, Language, QueryHandler};

    let mut cards = Vec::new();

    for form in [Form::Article, Form::Workshop] {
        let list = state
            .blog
            .handle(ListArticles {
                actor: Actor::Visitor,
                language: Language::French,
                form: form.into(),
                topic: None,
            })
            .await?;
        cards.extend(list.articles);
    }

    Ok(cards
        .into_iter()
        .map(|card| {
            let detail = Form::from(card.form).detail();
            card.addresses
                .into_iter()
                .filter_map(|(language, slug)| {
                    let lang = language.code().parse::<Locale>().ok()?;
                    Some((lang, detail.path(lang, slug.as_str())))
                })
                .collect()
        })
        .collect())
}

/// Whether the page exists only once something is published on it.
fn awaited(page: Page) -> bool {
    page == Page::Testimonials
        || WrittenPage::ALL
            .into_iter()
            .any(|known| known.page() == page)
}

/// A page's address in each language: the same segments in all of them.
fn translations(page: Page) -> Addresses {
    Locale::ALL.map(|lang| (lang, page.path(lang))).to_vec()
}

/// The pages the owner wrote and published.
async fn published_pages(state: &AppState) -> Result<Vec<Addresses>, site_application::SiteError> {
    use site_application::queries::PublishedPages;
    use sk_kernel::QueryHandler;

    let pages = state.pages.handle(PublishedPages).await?;
    Ok(pages
        .into_iter()
        .map(|name| translations(WrittenPage::from(name).page()))
        .collect())
}

/// The testimonials, and the page that gathers them.
async fn published_testimonials(
    state: &AppState,
) -> Result<Vec<Addresses>, client_application::ClientError> {
    use client_application::ListTestimonials;
    use sk_kernel::QueryHandler;

    let told = state.testimonials.handle(ListTestimonials).await?;
    let list = (!told.is_empty()).then(|| translations(Page::Testimonials));
    Ok(list
        .into_iter()
        .chain(told.into_iter().map(|told| {
            let id = told.id.to_string();
            Locale::ALL
                .map(|lang| (lang, Detail::Testimonial.path(lang, &id)))
                .to_vec()
        }))
        .collect())
}

/// One `<url>` per page and language, each listing all the translations.
fn sitemap_xml(origin: &str, details: &[Addresses]) -> String {
    let mut xml = String::from(concat!(
        r#"<?xml version="1.0" encoding="UTF-8"?>"#,
        "\n",
        r#"<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">"#,
        "\n",
    ));
    let pages = Page::ALL
        .into_iter()
        .filter(|page| page.is_public() && !awaited(*page))
        .map(translations);

    for paths in pages.chain(details.iter().cloned()) {
        for (_, path) in &paths {
            _ = writeln!(xml, "  <url>\n    <loc>{origin}{path}</loc>");

            for (alternate, path) in &paths {
                _ = writeln!(
                    xml,
                    r#"    <xhtml:link rel="alternate" hreflang="{}" href="{origin}{path}"/>"#,
                    alternate.code(),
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
        let case_study = Locale::ALL
            .map(|lang| (lang, Detail::CaseStudy.path(lang, "sk-website")))
            .to_vec();
        let french_article = vec![(Locale::fr, Detail::Article.path(Locale::fr, "le-cache"))];
        let xml = sitemap_xml("https://example.com", &[case_study, french_article]);
        let public = Page::ALL
            .iter()
            .filter(|page| page.is_public() && !awaited(**page))
            .count();
        assert_eq!(
            xml.matches("<url>").count(),
            (public + 1) * Locale::ALL.len() + 1
        );
        // An article told in one language lists that language alone.
        assert!(xml.contains("<loc>https://example.com/fr/articles/le-cache</loc>"));
        assert!(!xml.contains("/en/articles/le-cache"));
        assert!(xml.contains("<loc>https://example.com/en/projects/sk-website</loc>"));
        assert!(xml.contains(r#"hreflang="fr" href="https://example.com/fr/projects/sk-website""#));
        assert!(!xml.contains("/admin"));
        // A page the owner has not published is not there.
        assert!(!xml.contains("/about"));
        assert!(!xml.contains("/testimonials"));
        assert!(xml.contains("<loc>https://example.com/fr</loc>"));
        assert!(xml.contains(r#"hreflang="en" href="https://example.com/en""#));
        assert!(xml.contains(r#"hreflang="x-default" href="https://example.com/""#));
        assert!(xml.ends_with("</urlset>\n"));
    }

    #[test]
    fn robots_keep_crawlers_out_of_private_pages() {
        let robots = robots_txt("https://example.com");

        for path in [
            "/fr/sign-in",
            "/en/setup",
            "/en/account",
            "/auth/",
            "/fr/presentation/",
        ] {
            assert!(robots.contains(&format!("Disallow: {path}\n")), "{path}");
        }

        // The file is public: it must not tell where the workshop is.
        assert!(!robots.contains("admin"));
        assert!(!robots.contains("Disallow: /fr\n"));
        assert!(robots.ends_with("Sitemap: https://example.com/sitemap.xml\n"));
    }

    #[tokio::test]
    async fn the_root_redirects_to_the_negotiated_language() {
        let mut headers = HeaderMap::new();
        headers.insert(
            axum::http::header::ACCEPT_LANGUAGE,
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
