//! The method in hand, among three tools.

use leptos::prelude::*;
use leptos_icons::Icon;

use super::method::Method;
use super::state::SignIn;
use crate::i18n::{t_string, use_i18n};

/// The three ways to prove who one is. The marble marks the one chosen, as
/// it marks the current language.
#[component]
pub(super) fn MethodPicker(sign_in: SignIn) -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <fieldset class="methods">
            <legend class="sr-only">{move || t_string!(i18n, sign_in.method_legend)}</legend>
            {Method::ALL
                .into_iter()
                .map(|choice| {
                    let id = format!("method-{}", choice.code());
                    let target = id.clone();
                    view! {
                        <input
                            type="radio"
                            id=id
                            name="method"
                            value=choice.code()
                            prop:checked=move || sign_in.method.get() == choice
                            on:change=move |_| {
                                sign_in.method.set(choice);
                                sign_in.failure.set(None);
                            }
                        />
                        <label for=target>
                            <span class="method-icon" aria-hidden="true">
                                <Icon icon=choice.icon() />
                            </span>
                            {move || choice.label(i18n.get_locale())}
                        </label>
                    }
                })
                .collect_view()}
        </fieldset>
    }
}
