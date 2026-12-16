//! The city: one of the country's, the largest first, searched as it is
//! typed; closed until a country is picked.

use icondata_lu::LuMapPin;
use leptos::prelude::*;

use super::country::country_code;
use super::search::{kept, search_text};
use super::sheet::use_sheet;
use crate::features::account::SetupField;
use crate::features::geography::search_cities;
use crate::i18n::{t_string, use_i18n};
use crate::shared::components::{Choice, Combobox};

#[component]
pub(super) fn CityPicker() -> impl IntoView {
    let sheet = use_sheet();
    let i18n = use_i18n();
    let search = search_text(sheet.city_query, sheet.city);
    let cities = LocalResource::new(move || {
        let country = country_code(&sheet);
        let text = search.get();
        async move {
            match (country, text) {
                (Some(country), Some(text)) => {
                    let found = search_cities(country, text).await.unwrap_or_default();
                    Some(found.into_iter().map(Choice::from).collect())
                }
                (None, _) => Some(Vec::new()),
                (Some(_), None) => None,
            }
        }
    });
    let (choices, searching) = kept(cities);
    Effect::new(move |_| {
        if sheet.city.with(Option::is_some) {
            sheet.corrected(SetupField::City);
        }
    });
    let no_country = Signal::derive(move || sheet.country.with(Option::is_none));
    let placeholder = Signal::derive(move || {
        if no_country.get() {
            t_string!(i18n, setup.city_first).to_owned()
        } else {
            t_string!(i18n, setup.city_placeholder).to_owned()
        }
    });

    view! {
        <Combobox
            id="city"
            query=sheet.city_query
            choices
            searching
            icon=LuMapPin
            picked=sheet.city
            placeholder
            nothing=Signal::derive(move || t_string!(i18n, setup.nothing).to_owned())
            disabled=no_country
            invalid=sheet.wrong(SetupField::City)
            described_by="city-problem"
        />
    }
}
