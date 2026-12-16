//! The phone's dial code: every country, searched by name or by code.

use leptos::prelude::*;
use leptos_use::signal_debounced;

use super::DEBOUNCE_MS;
use super::choices::dial_choice;
use super::sheet::use_sheet;
use crate::features::geography::search_countries;
use crate::i18n::{t_string, use_i18n};
use crate::shared::components::Combobox;

#[component]
pub(super) fn DialPicker() -> impl IntoView {
    let sheet = use_sheet();
    let i18n = use_i18n();
    let text: Signal<String> = signal_debounced(sheet.dial_query, DEBOUNCE_MS);
    let dials = LocalResource::new(move || {
        let language = i18n.get_locale().code().to_owned();
        let picked = sheet
            .dial
            .with(|dial| dial.as_ref().map(|dial| dial.label.clone()));
        // Once picked, the field shows `+237`: every country is listed again.
        let text = text.get();
        let text = if picked.as_deref() == Some(text.as_str()) {
            String::new()
        } else {
            text
        };
        async move { search_countries(language, text).await.unwrap_or_default() }
    });
    let choices = Signal::derive(move || {
        dials
            .get()
            .unwrap_or_default()
            .into_iter()
            .take(40)
            .map(|country| {
                dial_choice(
                    &country.code,
                    country.dial_code,
                    &country.flag,
                    Some(country.name),
                )
            })
            .collect()
    });
    let label = Signal::derive(move || t_string!(i18n, setup.dial).to_owned());

    view! {
        <div class="phone-dial">
            <Combobox
                id="phone-dial"
                query=sheet.dial_query
                choices
                searching=Signal::derive(move || dials.get().is_none())
                picked=sheet.dial
                placeholder=label
                nothing=Signal::derive(move || t_string!(i18n, setup.nothing).to_owned())
                label
            />
        </div>
    }
}
