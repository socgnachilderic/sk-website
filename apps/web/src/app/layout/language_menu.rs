use leptos::html::Div;
use leptos::prelude::*;
use leptos_router::hooks::use_location;

use crate::app::routes::translate_path;
use crate::i18n::{Locale, t_string, use_i18n};
use crate::shared::components::{ChevronIcon, use_dismiss};

/// Where the page on screen lives in other languages, when the route table
/// cannot tell (an article's slug changes with its language). A page
/// provides it around its header; a language missing from it falls back on
/// the table.
#[derive(Debug, Clone)]
pub(crate) struct PageTranslations(pub(crate) Vec<(Locale, String)>);

/// The language dropdown: a pill with the current code, opening a menu that
/// names each language in its own language. The marble marks the current one.
///
/// Opens on click, closes on a click elsewhere or with Escape (focus returns
/// to the button). Choosing a language keeps the page and is remembered.
#[component]
pub(crate) fn LanguageMenu(
    /// Names the menu, so the button can point at it; unique in the page.
    id: &'static str,
) -> impl IntoView {
    let i18n = use_i18n();
    let location = use_location();
    let translations = use_context::<PageTranslations>();
    let address = move |lang: Locale| {
        translations
            .as_ref()
            .and_then(|PageTranslations(paths)| {
                paths
                    .iter()
                    .find(|(other, _)| *other == lang)
                    .map(|(_, path)| path.clone())
            })
            .unwrap_or_else(|| translate_path(&location.pathname.get(), lang))
    };
    let open = RwSignal::new(false);
    let container = NodeRef::<Div>::new();
    let button = NodeRef::<leptos::html::Button>::new();

    use_dismiss(open, container, button);

    view! {
        <div class="lang" data-open=move || open.get().to_string() node_ref=container>
            <button
                class="lang-btn"
                type="button"
                aria-expanded=move || open.get().to_string()
                aria-controls=id
                aria-label=move || t_string!(i18n, language.button_label)
                node_ref=button
                on:click=move |_| open.update(|open| *open = !*open)
            >
                {move || i18n.get_locale().code().to_uppercase()}
                <ChevronIcon />
            </button>
            <div class="lang-menu" id=id>
                <p class="caption" aria-hidden="true">
                    {move || t_string!(i18n, language.caption)}
                </p>
                <ul>
                    {Locale::ALL
                        .into_iter()
                        .map(|lang| {
                            let address = address.clone();
                            view! {
                                <li>
                                    <a
                                        href=move || address(lang)
                                        hreflang=lang.code()
                                        lang=lang.code()
                                        aria-current=move || (i18n.get_locale() == lang).then_some("true")
                                        on:click=move |_| {
                                            remember(lang);
                                            open.set(false);
                                        }
                                    >
                                        <span>{lang.native_name()}</span>
                                        <small>{lang.code().to_uppercase()}</small>
                                    </a>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </div>
        </div>
    }
}

/// Stores the chosen language in a cookie, so that `/` opens the site in it
/// on the next visit.
fn remember(lang: Locale) {
    #[cfg(feature = "hydrate")]
    {
        use leptos::wasm_bindgen::JsCast;

        const ONE_YEAR: u32 = 365 * 24 * 60 * 60;
        let cookie = format!(
            "{}={}; Path=/; Max-Age={ONE_YEAR}; SameSite=Lax",
            Locale::COOKIE,
            lang.code()
        );
        if let Ok(document) = document().dyn_into::<web_sys::HtmlDocument>() {
            _ = document.set_cookie(&cookie);
        }
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = lang;
}
