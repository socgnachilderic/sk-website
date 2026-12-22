//! The six figures of a one-time code, ruled as they are typed.

use leptos::html::Input;
use leptos::prelude::*;

use crate::i18n::{t_string, use_i18n};

/// Where the code received goes, once it was sent, over a graduated rule
/// that fills as the six digits are typed.
#[component]
pub(super) fn CodeField(input: NodeRef<Input>) -> impl IntoView {
    let i18n = use_i18n();
    let typed = RwSignal::new(0_usize);

    view! {
        <p class="done" role="status">{move || t_string!(i18n, sign_in.code_sent)}</p>
        <label for="one-time-code">{move || t_string!(i18n, sign_in.code_label)}</label>
        <span class="code-field">
            <input
                id="one-time-code"
                name="code"
                node_ref=input
                required
                inputmode="numeric"
                autocomplete="one-time-code"
                maxlength="7"
                placeholder="000000"
                on:input=move |event| {
                    typed.set(event_target_value(&event).chars().filter(char::is_ascii_digit).count());
                }
            />
            <span class="code-rule" aria-hidden="true">
                {(0..6)
                    .map(|digit| view! { <i class:filled=move || digit < typed.get()></i> })
                    .collect_view()}
            </span>
        </span>
    }
}
