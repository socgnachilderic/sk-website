//! Group 01, you: names, title and birth date.

use icondata_lu::{LuBriefcaseBusiness, LuUserRound};
use leptos::prelude::*;

use super::field::{Field, TextInput};
use super::group::Group;
use super::sheet::use_sheet;
use crate::features::account::SetupField;
use crate::i18n::td_string;
use crate::shared::components::{DatePicker, today};

#[component]
pub(super) fn YouGroup(done: Signal<bool>) -> impl IntoView {
    let sheet = use_sheet();
    let latest = Signal::derive(today);
    Effect::new(move |_| {
        if sheet.birthdate.with(Option::is_some) {
            sheet.corrected(SetupField::Birthdate);
        }
    });
    view! {
        <Group
            number="01"
            title=|l| td_string!(l, setup.groups.you)
            hint=|l| td_string!(l, setup.groups.you_hint)
            done
        >
            <Field id="first-name" label=|l| td_string!(l, setup.first_name) field=SetupField::FirstName>
                <TextInput id="first-name" value=sheet.first_name field=SetupField::FirstName icon=LuUserRound autocomplete="given-name" />
            </Field>
            <Field id="last-name" label=|l| td_string!(l, setup.last_name) field=SetupField::LastName>
                <TextInput id="last-name" value=sheet.last_name field=SetupField::LastName icon=LuUserRound autocomplete="family-name" />
            </Field>
            <Field id="job-title" label=|l| td_string!(l, setup.job_title) field=SetupField::JobTitle wide=true>
                <TextInput id="job-title" value=sheet.job_title field=SetupField::JobTitle icon=LuBriefcaseBusiness autocomplete="organization-title" />
            </Field>
            <Field id="birthdate" label=|l| td_string!(l, setup.birthdate) field=SetupField::Birthdate wide=true>
                <DatePicker
                    id="birthdate"
                    value=sheet.birthdate
                    latest
                    opens_years_back=30
                    invalid=sheet.wrong(SetupField::Birthdate)
                    described_by="birthdate-problem"
                />
            </Field>
        </Group>
    }
}
