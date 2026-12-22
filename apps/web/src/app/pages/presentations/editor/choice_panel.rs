use leptos::prelude::*;
use leptos_icons::Icon;

use super::Draft;
use crate::app::pages::presentations::kind_label;
use crate::features::presentations::ChoiceView;
use crate::i18n::{t_string, use_i18n};
use crate::shared::components::Tooltip;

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
        <aside class="card choice-panel" aria-labelledby="choices-heading">
            <header class="card-head">
                <h2 id="choices-heading">{move || t_string!(i18n, presentations.choices_heading)}</h2>
            </header>
            <div class="scroll">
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
            </div>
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
            <Tooltip text=move || {
                if chosen.get() {
                    t_string!(i18n, presentations.added).to_owned()
                } else {
                    t_string!(i18n, presentations.add).to_owned()
                }
            }>
            <button
                type="button"
                class="add"
                disabled=chosen
                on:click=move |_| draft.add(&choice)
            >
                <Icon icon=Signal::derive(move || if chosen.get() { icondata_lu::LuCheck } else { icondata_lu::LuPlus }) />
                <span class="sr-only">
                    {move || {
                        if chosen.get() {
                            t_string!(i18n, presentations.added)
                        } else {
                            t_string!(i18n, presentations.add)
                        }
                    }}
                </span>
            </button>
            </Tooltip>
        </li>
    }
}
