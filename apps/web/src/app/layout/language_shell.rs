use leptos::prelude::*;
use leptos_router::components::Outlet;
use leptos_router::hooks::use_params_map;

use super::{DraftingAids, RouteProgress};
use crate::app::pages::NotFoundPage;
use crate::features::audience::TrafficCounter;
use crate::i18n::{Locale, use_i18n};

/// The view of the `:lang` route every page sits under: the language the
/// address names becomes the language of the `leptos_i18n` context, and an
/// address naming none of the site's languages is not found.
///
/// The locale is set as soon as the parameter changes, before the page below
/// renders (on the server, at hydration, and on each navigation), so a page
/// never asks for its data in the language it is leaving. The frame that
/// speaks the language (the routing line, the traffic counter, the drafting
/// aids) sits here too, under the language, as the `leptos_i18n` book advises.
#[component]
pub(crate) fn LanguageShell(
    /// Whether the router is loading the next page.
    loading: ReadSignal<bool>,
) -> impl IntoView {
    let i18n = use_i18n();
    let params = use_params_map();
    let named = Memo::new(move |_| {
        params
            .read()
            .get("lang")
            .and_then(|code| code.parse::<Locale>().ok())
    });
    let speak = ImmediateEffect::new_isomorphic(move || {
        if let Some(lang) = named.get()
            && lang != i18n.get_locale_untracked()
        {
            i18n.set_locale(lang);
        }
    });
    on_cleanup(move || drop(speak));

    view! {
        <Show when=move || named.get().is_some() fallback=NotFoundPage>
            <RouteProgress loading />
            <TrafficCounter />
            <DraftingAids>
                <Outlet />
            </DraftingAids>
        </Show>
    }
}
