//! The list a combobox unrolls: the suggestions, keyed so that a new search
//! updates the rows instead of drawing them again; the one in hand on a
//! tint, the one picked ticked; or a note when there is none.

use icondata_lu::LuCheck;
use leptos::html::Ul;
use leptos::prelude::*;
use leptos_icons::Icon;

use super::Choice;

/// The id of the option `key` of the combobox `id`.
pub(super) fn option_id(id: &str, key: &str) -> String {
    format!("{id}-choice-{key}")
}

#[component]
pub(super) fn ChoiceList(
    id: &'static str,
    choices: Signal<Vec<Choice>>,
    searching: Signal<bool>,
    picked: RwSignal<Option<Choice>>,
    active: RwSignal<Option<String>>,
    nothing: Signal<String>,
    expanded: Signal<bool>,
    list: NodeRef<Ul>,
    /// Picks a suggestion.
    pick: Callback<Choice>,
) -> impl IntoView {
    let note = move || {
        choices.with(Vec::is_empty).then(|| {
            let text = if searching.get() {
                "…".to_owned()
            } else {
                nothing.get()
            };

            view! { <li class="combobox-note" role="presentation">{text}</li> }
        })
    };
    let row = move |choice: Choice| {
        let key = choice.key.clone();
        let (in_hand, chosen) = (key.clone(), key.clone());
        let taken = choice.clone();
        view! {
            <li
                id=option_id(id, &key)
                role="option"
                class:active=move || active.with(|active| active.as_deref() == Some(in_hand.as_str()))
                aria-selected=move || {
                    picked
                        .with(|picked| picked.as_ref().is_some_and(|picked| picked.key == chosen))
                        .to_string()
                }
                // Before the field's blur, which would close the list.
                on:mousedown=move |event| {
                    event.prevent_default();
                    pick.run(taken.clone());
                }
            >
                <span class="combobox-lead" aria-hidden="true">{choice.lead}</span>
                <span class="combobox-label">{choice.label}</span>
                {choice.detail.map(|detail| view! { <span class="combobox-detail">{detail}</span> })}
                <span class="combobox-tick" aria-hidden="true">
                    <Icon icon=LuCheck />
                </span>
            </li>
        }
    };

    view! {
        <ul
            id=format!("{id}-choices")
            role="listbox"
            class="combobox-list"
            hidden=move || !expanded.get()
            node_ref=list
        >
            <For each=move || choices.get() key=|choice| choice.key.clone() children=row />
            {note}
        </ul>
    }
}
