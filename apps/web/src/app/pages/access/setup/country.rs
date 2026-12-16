//! The country, searched as it is typed. Picking one resets the city and
//! brings its dial code to the phone, unless one was picked there by hand.

use leptos::prelude::*;
use leptos_use::signal_debounced;

use super::DEBOUNCE_MS;
use super::choices::dial_choice;
use super::sheet::{Sheet, use_sheet};
use crate::features::account::SetupField;
use crate::features::geography::search_countries;
use crate::i18n::{t_string, use_i18n};
use crate::shared::components::{Choice, Combobox};

/// The code of the country picked.
pub(super) fn country_code(sheet: &Sheet) -> Option<String> {
    sheet
        .country
        .with(|country| country.as_ref().map(|country| country.key.clone()))
}

/// What a new country changes elsewhere on the sheet.
fn follow() {
    let sheet = use_sheet();
    Effect::new(move |previous: Option<Option<String>>| {
        let code = country_code(&sheet);
        if previous.is_some_and(|previous| previous != code) {
            sheet.city.set(None);
            sheet.city_query.set(String::new());
        }
        if let Some(country) = sheet.country.get_untracked()
            && !sheet.dial_chosen.get_untracked()
            && let Some(dial_code) = country
                .detail
                .as_deref()
                .and_then(|dial| dial.trim_start_matches('+').parse().ok())
        {
            let flag = country.lead.as_deref().unwrap_or_default();
            let dial = dial_choice(&country.key, dial_code, flag, Some(country.label.clone()));
            sheet.dial_query.set(dial.label.clone());
            sheet.dial.set(Some(dial));
        }
        if code.is_some() {
            sheet.corrected(SetupField::Country);
        }
        code
    });
    // A dial code picked by hand stays, whatever the country.
    Effect::new(move |previous: Option<Option<String>>| {
        let key = sheet
            .dial
            .with(|dial| dial.as_ref().map(|dial| dial.key.clone()));
        if previous.is_some_and(|previous| previous != key) && key != country_code(&sheet) {
            sheet.dial_chosen.set(true);
        }
        key
    });
}

#[component]
pub(super) fn CountryPicker() -> impl IntoView {
    let sheet = use_sheet();
    let i18n = use_i18n();
    follow();
    let text: Signal<String> = signal_debounced(sheet.country_query, DEBOUNCE_MS);
    let countries = LocalResource::new(move || {
        let language = i18n.get_locale().code().to_owned();
        let text = text.get();
        async move { search_countries(language, text).await.unwrap_or_default() }
    });
    let choices = Signal::derive(move || {
        countries
            .get()
            .unwrap_or_default()
            .into_iter()
            .take(40)
            .map(Choice::from)
            .collect()
    });

    view! {
        <Combobox
            id="country"
            query=sheet.country_query
            choices
            searching=Signal::derive(move || countries.get().is_none())
            picked=sheet.country
            placeholder=Signal::derive(move || t_string!(i18n, setup.country_placeholder).to_owned())
            nothing=Signal::derive(move || t_string!(i18n, setup.nothing).to_owned())
            invalid=sheet.wrong(SetupField::Country)
            described_by="country-problem"
        />
    }
}
