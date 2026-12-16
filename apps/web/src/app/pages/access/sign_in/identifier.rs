//! The account's email address or phone number.

use icondata_lu::{LuAtSign, LuSmartphone};
use leptos::html::Input;
use leptos::prelude::*;
use leptos_icons::Icon;

use super::state::SignIn;
use crate::i18n::{t_string, use_i18n};

/// The email address or the phone number, with an icon that follows what is
/// typed: an at sign, or a phone once it starts like a number.
#[component]
pub(super) fn IdentifierField(input: NodeRef<Input>, sign_in: SignIn) -> impl IntoView {
    let i18n = use_i18n();
    let icon = move || {
        let typed = sign_in.identifier.get();
        let phone = typed
            .trim_start()
            .starts_with(|c: char| c == '+' || c.is_ascii_digit());
        if phone { LuSmartphone } else { LuAtSign }
    };

    view! {
        <label for="identifier">{move || t_string!(i18n, sign_in.identifier_label)}</label>
        <span class="field">
            <span class="field-icon" aria-hidden="true">
                <Icon icon=Signal::derive(icon) />
            </span>
            <input
                id="identifier"
                name="username"
                node_ref=input
                required
                autocomplete="username webauthn"
                autocapitalize="none"
                spellcheck="false"
                aria-describedby="identifier-hint"
                on:input=move |event| {
                    sign_in.identifier.set(event_target_value(&event));
                    sign_in.code_sent.set(false);
                    sign_in.failure.set(None);
                }
            />
        </span>
        <small id="identifier-hint">{move || t_string!(i18n, sign_in.identifier_hint)}</small>
    }
}
