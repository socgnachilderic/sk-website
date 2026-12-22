use leptos::prelude::*;

use crate::i18n::{Locale, use_i18n};

/// A sheet of the workshop: its heading over a rule, then its body. `aside`
/// sits at the end of the heading: a count, a small action.
#[component]
pub(crate) fn Card(
    heading: fn(Locale) -> &'static str,
    /// Extra classes for the card, for a page's own layout.
    #[prop(optional)]
    class: &'static str,
    #[prop(optional)] aside: Option<Children>,
    children: Children,
) -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <section class=format!("card {class}")>
            <header class="card-head">
                <h2>{move || heading(i18n.get_locale())}</h2>
                {aside.map(|aside| aside())}
            </header>
            <div class="card-body">{children()}</div>
        </section>
    }
}
