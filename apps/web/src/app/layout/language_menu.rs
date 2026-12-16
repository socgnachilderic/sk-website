use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos_router::hooks::use_location;

use crate::app::routes::translate_path;
use crate::shared::components::ChevronIcon;
use crate::shared::i18n::{Lang, use_lang, use_messages};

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
    let t = use_messages();
    let current = use_lang();
    let location = use_location();
    let open = RwSignal::new(false);
    let container = NodeRef::<Div>::new();
    let button = NodeRef::<leptos::html::Button>::new();

    let outside_click = window_event_listener(ev::click, move |event| {
        let inside = container.get_untracked().is_some_and(|container| {
            event_target_node(&event).is_some_and(|target| container.contains(Some(&target)))
        });
        if !inside {
            open.set(false);
        }
    });
    let escape = window_event_listener(ev::keydown, move |event| {
        if event.key() == "Escape" && open.get_untracked() {
            open.set(false);
            if let Some(button) = button.get_untracked() {
                _ = button.focus();
            }
        }
    });
    on_cleanup(move || {
        outside_click.remove();
        escape.remove();
    });

    view! {
        <div class="lang" data-open=move || open.get().to_string() node_ref=container>
            <button
                class="lang-btn"
                type="button"
                aria-expanded=move || open.get().to_string()
                aria-controls=id
                aria-label=move || t.get().language.button_label
                node_ref=button
                on:click=move |_| open.update(|open| *open = !*open)
            >
                {move || current.get().code().to_uppercase()}
                <ChevronIcon />
            </button>
            <div class="lang-menu" id=id>
                <p class="caption" aria-hidden="true">
                    {move || t.get().language.caption}
                </p>
                <ul>
                    {Lang::ALL
                        .into_iter()
                        .map(|lang| {
                            view! {
                                <li>
                                    <a
                                        href=move || translate_path(&location.pathname.get(), lang)
                                        hreflang=lang.code()
                                        lang=lang.code()
                                        aria-current=move || (current.get() == lang).then_some("true")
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

/// The node a DOM event was dispatched to.
fn event_target_node(event: &ev::MouseEvent) -> Option<leptos::web_sys::Node> {
    use leptos::wasm_bindgen::JsCast;

    event.target()?.dyn_into().ok()
}

/// Stores the chosen language in a cookie, so that `/` opens the site in it
/// on the next visit.
fn remember(lang: Lang) {
    #[cfg(feature = "hydrate")]
    {
        use leptos::wasm_bindgen::JsCast;

        const ONE_YEAR: u32 = 365 * 24 * 60 * 60;
        let cookie = format!(
            "{}={}; Path=/; Max-Age={ONE_YEAR}; SameSite=Lax",
            Lang::COOKIE,
            lang.code()
        );
        if let Ok(document) = document().dyn_into::<web_sys::HtmlDocument>() {
            _ = document.set_cookie(&cookie);
        }
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = lang;
}
