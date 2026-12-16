//! A step of the sheet: its fields, shown alone while it is the one in hand.
//! The others stay in the page, hidden and inert, so what they hold and
//! what they watch go on.

use leptos::prelude::*;

use super::sheet::use_sheet;
use crate::i18n::{Locale, use_i18n};

#[component]
pub(super) fn Group(
    /// Which step this is, from 0.
    index: usize,
    title: fn(Locale) -> &'static str,
    hint: fn(Locale) -> &'static str,
    children: Children,
) -> impl IntoView {
    let sheet = use_sheet();
    let i18n = use_i18n();
    let away = move || sheet.step.get() != index;
    view! {
        <section
            class="setup-step"
            class:back=move || !sheet.forward.get()
            hidden=away
            inert=away
            aria-labelledby=format!("setup-step-{index}")
        >
            <h2 class="sr-only" id=format!("setup-step-{index}")>{move || title(i18n.get_locale())}</h2>
            <p class="setup-step-hint">{move || hint(i18n.get_locale())}</p>
            <div class="setup-fields">{children()}</div>
        </section>
    }
}
