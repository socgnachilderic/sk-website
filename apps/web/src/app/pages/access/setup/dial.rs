//! The phone's dial code: a button with the flag and the code, opening every
//! country, searched by name or by code.

use leptos::prelude::*;
use leptos_use::signal_debounced;

use super::DEBOUNCE_MS;
use super::choices::dial_choice;
use super::search::kept;
use super::sheet::use_sheet;
use crate::features::geography::search_countries;
use crate::i18n::{t_string, use_i18n};
use crate::shared::components::SearchMenu;

#[component]
pub(super) fn DialPicker() -> impl IntoView {
    let sheet = use_sheet();
    let i18n = use_i18n();
    let text: Signal<String> = signal_debounced(sheet.dial_query, DEBOUNCE_MS);
    let dials = LocalResource::new(move || {
        let language = i18n.get_locale().code().to_owned();
        let text = text.get();
        async move {
            let found = search_countries(language, text).await.unwrap_or_default();
            Some(
                found
                    .into_iter()
                    .map(|country| {
                        dial_choice(
                            &country.code,
                            country.dial_code,
                            &country.flag,
                            Some(country.name),
                        )
                    })
                    .collect(),
            )
        }
    });
    let (choices, searching) = kept(dials);

    view! {
        <SearchMenu
            id="phone-dial"
            search_id="phone-dial-search"
            query=sheet.dial_query
            choices
            searching
            picked=sheet.dial
            label=Signal::derive(move || t_string!(i18n, setup.dial).to_owned())
            placeholder=Signal::derive(move || t_string!(i18n, setup.dial_search).to_owned())
            nothing=Signal::derive(move || t_string!(i18n, setup.nothing).to_owned())
        />
    }
}
