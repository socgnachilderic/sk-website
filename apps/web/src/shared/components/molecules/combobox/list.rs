//! The list a combobox unrolls: the suggestions, the one in hand on a tint,
//! the one picked marked; or a note when there is none.

use leptos::prelude::*;

use super::Choice;

/// The id of the option at `index` of the combobox `id`.
pub(super) fn option_id(id: &str, index: usize) -> String {
    format!("{id}-choice-{index}")
}

#[component]
pub(super) fn ChoiceList(
    id: &'static str,
    choices: Signal<Vec<Choice>>,
    searching: Signal<bool>,
    picked: RwSignal<Option<Choice>>,
    active: RwSignal<Option<usize>>,
    nothing: Signal<String>,
    expanded: Signal<bool>,
    /// Picks a suggestion.
    pick: Callback<Choice>,
) -> impl IntoView {
    let is_picked = move |key: &str| {
        picked.with(|picked| picked.as_ref().is_some_and(|picked| picked.key == key))
    };
    let option = move |index: usize, choice: Choice| {
        let key = choice.key.clone();
        let chosen = choice.clone();
        view! {
            <li
                id=option_id(id, index)
                role="option"
                class:active=move || active.get() == Some(index)
                aria-selected=move || is_picked(&key).to_string()
                // Before the field's blur, which would close the list.
                on:mousedown=move |event| {
                    event.prevent_default();
                    pick.run(chosen.clone());
                }
            >
                {choice.lead.map(|lead| view! { <span class="combobox-lead" aria-hidden="true">{lead}</span> })}
                <span class="combobox-label">{choice.label}</span>
                {choice.detail.map(|detail| view! { <span class="combobox-detail">{detail}</span> })}
            </li>
        }
    };

    view! {
        <ul id=format!("{id}-choices") role="listbox" class="combobox-list" hidden=move || !expanded.get()>
            {move || {
                let found = choices.get();
                if found.is_empty() {
                    let note = if searching.get() { "…".to_owned() } else { nothing.get() };
                    return view! { <li class="combobox-note" role="presentation">{note}</li> }.into_any();
                }
                found.into_iter().enumerate().map(|(index, choice)| option(index, choice)).collect_view().into_any()
            }}
        </ul>
    }
}
