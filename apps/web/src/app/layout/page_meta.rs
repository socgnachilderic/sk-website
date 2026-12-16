use leptos::prelude::*;
use leptos_meta::{Link, Meta, Title};

use crate::app::routes::Page;
use crate::i18n::{Locale, t_string, use_i18n};

/// Size of the share cards in `public/og/`.
const SHARE_IMAGE_SIZE: (u32, u32) = (1200, 630);

/// The `<head>` of a page: title and description, then, for a page of the
/// route table, its canonical address, its translations and the link preview.
/// Any other page (an error) is kept out of search engines.
#[component]
pub(crate) fn PageMeta(
    /// The document title.
    #[prop(into)]
    title: Signal<String>,
    /// The page shown; `None` for a page that must not be indexed.
    page: Option<Page>,
    /// What the link preview says, when the page has more to say than the
    /// site's usual line.
    #[prop(optional, into)]
    share: Option<Signal<String>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let description = move || t_string!(i18n, meta.description);
    let share = share.unwrap_or_else(|| {
        Signal::derive(move || t_string!(i18n, meta.share_description).to_owned())
    });

    view! {
        <Title text=title />
        <Meta name="description" content=description />
        {match page {
            Some(page) => view! { <Indexable page title share /> }.into_any(),
            None => view! { <Meta name="robots" content="noindex" /> }.into_any(),
        }}
    }
}

#[component]
fn Indexable(page: Page, title: Signal<String>, share: Signal<String>) -> impl IntoView {
    let i18n = use_i18n();
    let origin = site_origin();
    let address = {
        let origin = origin.clone();
        move |path: &str| format!("{origin}{path}")
    };
    let canonical = {
        let address = address.clone();
        move || address(page.path(i18n.get_locale()))
    };
    let share_image = {
        let origin = origin.clone();
        move || format!("{origin}/og/{}.png", i18n.get_locale().code())
    };
    let other_locales = move || {
        Locale::ALL
            .into_iter()
            .filter(|other| *other != i18n.get_locale())
            .map(
                |other| view! { <Meta property="og:locale:alternate" content=other.og_locale() /> },
            )
            .collect_view()
    };

    view! {
        // `<Link>` attributes are not reactive: rebuild the tag with the language.
        {
            let canonical = canonical.clone();
            move || view! { <Link rel="canonical" href=canonical() /> }
        }
        {Locale::ALL
            .into_iter()
            .map(|lang| {
                view! { <Link rel="alternate" hreflang=lang.code() href=address(page.path(lang)) /> }
            })
            .collect_view()}
        <Link rel="alternate" hreflang="x-default" href=format!("{origin}/") />
        <Meta property="og:type" content="website" />
        <Meta property="og:url" content=canonical />
        <Meta property="og:title" content=title />
        <Meta property="og:description" content=share />
        <Meta property="og:locale" content=move || i18n.get_locale().og_locale() />
        {other_locales}
        <Meta property="og:image" content=share_image />
        <Meta property="og:image:width" content=SHARE_IMAGE_SIZE.0.to_string() />
        <Meta property="og:image:height" content=SHARE_IMAGE_SIZE.1.to_string() />
        <Meta property="og:image:alt" content=move || t_string!(i18n, meta.share_image_alt) />
        <Meta name="twitter:card" content="summary_large_image" />
    }
}

/// Scheme and host of the public site, without a trailing slash: from the
/// configuration on the server, from the address bar in the browser.
fn site_origin() -> String {
    #[cfg(feature = "ssr")]
    {
        use_context::<crate::server::AppState>()
            .map(|state| state.site().origin().to_owned())
            .unwrap_or_default()
    }
    #[cfg(not(feature = "ssr"))]
    {
        window().location().origin().unwrap_or_default()
    }
}
