use leptos::prelude::*;

use super::Draft;
use crate::app::pages::presentations::kind_label;
use crate::features::presentations::ChoiceView;
use crate::i18n::{t_string, use_i18n};

/// The order of the groups of choices.
const KINDS: [&str; 5] = [
    "experience",
    "project",
    "education",
    "certification",
    "skill",
];

/// The catalogue and the published projects, grouped by kind; each can be
/// added once.
#[component]
pub(super) fn ChoicePanel() -> impl IntoView {
    let i18n = use_i18n();
    let draft = Draft::use_draft();
    let groups: Vec<(&'static str, Vec<ChoiceView>)> = draft.choices.with_value(|choices| {
        KINDS
            .into_iter()
            .map(|kind| {
                let of_kind = choices
                    .iter()
                    .filter(|choice| choice.kind == kind)
                    .cloned()
                    .collect();
                (kind, of_kind)
            })
            .filter(|(_, of_kind): &(&str, Vec<ChoiceView>)| !of_kind.is_empty())
            .collect()
    });

    view! {
        <aside class="panel choice-panel">
            <h2>{move || t_string!(i18n, presentations.choices_heading)}</h2>
            {groups
                .into_iter()
                .map(|(kind, choices)| {
                    view! {
                        <section class="choice-group">
                            <h3>{move || kind_label(i18n.get_locale(), kind)}</h3>
                            <ul>
                                {choices
                                    .into_iter()
                                    .map(|choice| view! { <ChoiceRow choice /> })
                                    .collect_view()}
                            </ul>
                        </section>
                    }
                })
                .collect_view()}
        </aside>
    }
}

/// One thing to choose, and the button that adds it.
#[component]
fn ChoiceRow(choice: ChoiceView) -> impl IntoView {
    let i18n = use_i18n();
    let draft = Draft::use_draft();
    let chosen = {
        let choice = choice.clone();
        Signal::derive(move || draft.is_chosen(&choice))
    };
    let title = choice.title.clone();
    let detail = choice.detail.clone();

    view! {
        <li class="choice-row" class:chosen=chosen>
            <span>
                <b>{title}</b>
                {detail.map(|detail| view! { <small>{detail}</small> })}
            </span>
            <button
                type="button"
                class="link-button"
                disabled=chosen
                on:click=move |_| draft.add(&choice)
            >
                {move || {
                    if chosen.get() {
                        t_string!(i18n, presentations.added)
                    } else {
                        t_string!(i18n, presentations.add)
                    }
                }}
            </button>
        </li>
    }
}
