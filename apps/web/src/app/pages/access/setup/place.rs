//! Group 03, where: the country, then one of its cities.

use leptos::prelude::*;

use super::city::CityPicker;
use super::country::CountryPicker;
use super::field::Field;
use super::group::Group;
use crate::features::account::SetupField;
use crate::i18n::td_string;

#[component]
pub(super) fn PlaceGroup(done: Signal<bool>) -> impl IntoView {
    view! {
        <Group
            number="03"
            title=|l| td_string!(l, setup.groups.place)
            hint=|l| td_string!(l, setup.groups.place_hint)
            done
        >
            <Field id="country" label=|l| td_string!(l, setup.country) field=SetupField::Country>
                <CountryPicker />
            </Field>
            <Field id="city" label=|l| td_string!(l, setup.city) field=SetupField::City>
                <CityPicker />
            </Field>
        </Group>
    }
}
