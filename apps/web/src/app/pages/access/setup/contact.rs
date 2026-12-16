//! Group 02, reaching you: the email and the phone.

use icondata_lu::LuAtSign;
use leptos::prelude::*;

use super::field::{Field, TextInput};
use super::group::Group;
use super::phone::PhoneField;
use super::sheet::use_sheet;
use crate::features::account::SetupField;
use crate::i18n::td_string;

#[component]
pub(super) fn ContactGroup(done: Signal<bool>) -> impl IntoView {
    let sheet = use_sheet();
    view! {
        <Group
            number="02"
            title=|l| td_string!(l, setup.groups.contact)
            hint=|l| td_string!(l, setup.groups.contact_hint)
            done
        >
            <Field id="email" label=|l| td_string!(l, setup.email) field=SetupField::Email wide=true>
                <TextInput id="email" value=sheet.email field=SetupField::Email icon=LuAtSign kind="email" autocomplete="email" />
            </Field>
            <Field id="phone" label=|l| td_string!(l, setup.phone) field=SetupField::Phone wide=true>
                <PhoneField />
            </Field>
        </Group>
    }
}
