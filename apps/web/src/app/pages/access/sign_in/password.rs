//! The password, shown on demand.

use icondata_lu::{LuEye, LuEyeOff, LuKeyRound};
use leptos::html::Input;
use leptos::prelude::*;
use leptos_icons::Icon;

use crate::i18n::{t_string, use_i18n};

/// The password, with a button that shows it while it is typed.
#[component]
pub(super) fn PasswordField(input: NodeRef<Input>) -> impl IntoView {
    let i18n = use_i18n();
    let shown = RwSignal::new(false);
    let toggle_label = move || {
        if shown.get() {
            t_string!(i18n, sign_in.hide_password)
        } else {
            t_string!(i18n, sign_in.show_password)
        }
    };

    view! {
        <label for="password">{move || t_string!(i18n, sign_in.password_label)}</label>
        <span class="field">
            <span class="field-icon" aria-hidden="true">
                <Icon icon=LuKeyRound />
            </span>
            <input
                id="password"
                name="password"
                type=move || if shown.get() { "text" } else { "password" }
                node_ref=input
                required
                autocomplete="current-password"
            />
            <button
                class="field-toggle"
                type="button"
                aria-label=toggle_label
                aria-pressed=move || shown.get().to_string()
                on:click=move |_| shown.update(|shown| *shown = !*shown)
            >
                <Icon icon=Signal::derive(move || if shown.get() { LuEyeOff } else { LuEye }) />
            </button>
        </span>
    }
}
