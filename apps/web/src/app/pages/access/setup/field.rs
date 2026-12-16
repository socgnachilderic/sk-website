//! A field of the sheet: its label, its control, and what is wrong with it;
//! and the text input most fields use.

use leptos::prelude::*;
use leptos_icons::Icon;

use super::sheet::use_sheet;
use crate::features::account::SetupField;
use crate::i18n::{Locale, use_i18n};

/// A label, its control, and what is wrong with it.
#[component]
pub(super) fn Field(
    id: &'static str,
    label: fn(Locale) -> &'static str,
    field: SetupField,
    #[prop(optional)] wide: bool,
    children: Children,
) -> impl IntoView {
    let sheet = use_sheet();
    let i18n = use_i18n();
    let wrong = sheet.wrong(field);
    // The second password tells only that the two differ.
    let speaks = id != "password-again";
    view! {
        <div class="setup-field" class:wide=wide class:wrong=wrong>
            <label for=id>{move || label(i18n.get_locale())}</label>
            {children()}
            <p class="setup-problem" id=format!("{id}-problem") aria-live="polite">
                {move || {
                    (speaks && wrong.get())
                        .then(|| sheet.failure.get().map(|failure| failure.message(i18n.get_locale())))
                        .flatten()
                }}
            </p>
        </div>
    }
}

/// A text input bound to `value`, with a line icon.
#[component]
pub(super) fn TextInput(
    id: &'static str,
    value: RwSignal<String>,
    field: SetupField,
    icon: icondata_core::Icon,
    #[prop(default = "text")] kind: &'static str,
    #[prop(default = "off")] autocomplete: &'static str,
) -> impl IntoView {
    let sheet = use_sheet();
    let wrong = sheet.wrong(field);
    view! {
        <span class="setup-input">
            <span class="setup-input-icon" aria-hidden="true">
                <Icon icon />
            </span>
            <input
                id=id
                name=id
                type=kind
                autocomplete=autocomplete
                aria-invalid=move || wrong.get().then_some("true")
                aria-describedby=format!("{id}-problem")
                prop:value=move || value.get()
                on:input=move |event| {
                    value.set(event_target_value(&event));
                    sheet.corrected(field);
                }
            />
        </span>
    }
}
