//! A numbered group of the sheet, with its drafting balloon, ticked once
//! complete.

use icondata_lu::LuCheck;
use leptos::prelude::*;
use leptos_icons::Icon;

use crate::i18n::{Locale, use_i18n};

/// A numbered group of the sheet, ticked once complete.
#[component]
pub(super) fn Group(
    number: &'static str,
    title: fn(Locale) -> &'static str,
    hint: fn(Locale) -> &'static str,
    done: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <section class="setup-group" class:done=done>
            <header class="setup-group-head">
                <span class="setup-group-number">{number}</span>
                <h2>{move || title(i18n.get_locale())}</h2>
                <span class="setup-group-check" aria-hidden="true">
                    <Icon icon=LuCheck />
                </span>
                <p>{move || hint(i18n.get_locale())}</p>
            </header>
            <div class="setup-fields">{children()}</div>
        </section>
    }
}
