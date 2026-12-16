use leptos::prelude::*;
use leptos_meta::Html;
use leptos_router::hooks::use_location;

use super::{Lang, Messages};

/// The language of the page on screen, shared with every component below
/// [`LanguageScope`].
#[derive(Debug, Clone, Copy)]
struct CurrentLang(Memo<Lang>);

/// The language of the page on screen. Panics outside [`LanguageScope`].
pub(crate) fn use_lang() -> Memo<Lang> {
    expect_context::<CurrentLang>().0
}

/// The interface strings in the language of the page on screen.
pub(crate) fn use_messages() -> Signal<&'static Messages> {
    let lang = use_lang();
    Signal::derive(move || lang.get().messages())
}

/// Follows the language named in the URL and writes it on `<html lang>`.
/// Must sit inside the `<Router>`.
#[component]
pub(crate) fn LanguageScope(children: Children) -> impl IntoView {
    let location = use_location();
    let unnamed = language_of_unnamed_pages();
    let lang = Memo::new(move |_| Lang::from_path(&location.pathname.read()).unwrap_or(unnamed));
    provide_context(CurrentLang(lang));

    view! {
        <Html {..} lang=move || lang.get().code() />
        {children()}
    }
}

/// The language of a page whose URL names none, such as an unknown address:
/// the server negotiates it from the request, then the browser keeps the
/// choice the server wrote on `<html lang>`.
fn language_of_unnamed_pages() -> Lang {
    #[cfg(feature = "ssr")]
    {
        use axum::http::header::{ACCEPT_LANGUAGE, COOKIE};
        use axum::http::request::Parts;

        use_context::<Parts>().map_or(Lang::FALLBACK, |request| {
            let header = |name| {
                request
                    .headers
                    .get(name)
                    .and_then(|value| value.to_str().ok())
            };
            Lang::negotiate(header(COOKIE), header(ACCEPT_LANGUAGE))
        })
    }
    #[cfg(not(feature = "ssr"))]
    {
        document()
            .document_element()
            .and_then(|root| root.get_attribute("lang"))
            .and_then(|code| Lang::from_code(&code))
            .unwrap_or(Lang::FALLBACK)
    }
}
