use leptos::prelude::*;

use crate::i18n::{Locale, use_i18n};

/// The heading of a page: its title and what it is for on the left, its
/// actions on the right, straight on the paper rather than in a card.
#[component]
pub(crate) fn PageHead(
    #[prop(into)] title: Signal<String>,
    /// What the page is for.
    #[prop(optional)]
    lead: Option<fn(Locale) -> &'static str>,
    /// What the page says now, drawn from its data, in place of `lead`.
    #[prop(optional, into)]
    told: Option<Signal<String>>,
    /// The page's actions.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <header class="page-head">
            <div>
                <h1>{title}</h1>
                {lead.map(|lead| view! { <p>{move || lead(i18n.get_locale())}</p> })}
                {told.map(|told| view! { <p>{told}</p> })}
            </div>
            {children.map(|actions| view! { <div class="actions">{actions()}</div> })}
        </header>
    }
}
