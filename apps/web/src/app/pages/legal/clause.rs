use leptos::prelude::*;

use crate::i18n::{Locale, use_i18n};

/// A heading of the notice, read in the page's language.
pub(super) type Heading = fn(Locale) -> &'static str;

/// One clause of a notice: its heading, then what it says.
#[component]
pub(super) fn Clause(heading: Heading, children: Children) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <section class="clause">
            <h2>{move || heading(i18n.get_locale())}</h2>
            {children()}
        </section>
    }
}
