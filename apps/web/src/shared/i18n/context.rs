use leptos::prelude::*;
use leptos_meta::Html;
use leptos_router::hooks::use_location;

use crate::i18n::{I18nSubContextProvider, Locale};

/// Speaks the language named in the URL: every component below reads it with
/// `use_i18n`, and `<html lang>` follows it. Must sit inside the `<Router>`.
///
/// The URL is the only source of the language, so the `leptos_i18n` context is
/// a subcontext driven by it, without its cookie: the visitor's choice is
/// remembered by the language menu, for addresses that name no language.
#[component]
pub(crate) fn LanguageScope(children: Children) -> impl IntoView {
    let location = use_location();
    let unnamed = language_of_unnamed_pages();
    let locale =
        Memo::new(move |_| Locale::from_path(&location.pathname.read()).unwrap_or(unnamed));

    view! {
        <Html {..} lang=move || locale.get().code() />
        <I18nSubContextProvider initial_locale=locale>{children()}</I18nSubContextProvider>
    }
}

/// The language of a page whose URL names none, such as an unknown address:
/// the server negotiates it from the request, then the browser keeps the
/// choice the server wrote on `<html lang>`.
fn language_of_unnamed_pages() -> Locale {
    #[cfg(feature = "ssr")]
    {
        use axum::http::header::{ACCEPT_LANGUAGE, COOKIE};
        use axum::http::request::Parts;

        use_context::<Parts>().map_or(Locale::FALLBACK, |request| {
            let header = |name| {
                request
                    .headers
                    .get(name)
                    .and_then(|value| value.to_str().ok())
            };
            Locale::negotiate(header(COOKIE), header(ACCEPT_LANGUAGE))
        })
    }
    #[cfg(not(feature = "ssr"))]
    {
        document()
            .document_element()
            .and_then(|root| root.get_attribute("lang"))
            .and_then(|code| Locale::from_code(&code))
            .unwrap_or(Locale::FALLBACK)
    }
}
