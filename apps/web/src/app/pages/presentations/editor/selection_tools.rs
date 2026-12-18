use leptos::prelude::*;

use super::Draft;
use crate::i18n::{t_string, use_i18n};

/// Moves a selection up or down, or removes it.
#[component]
pub(super) fn SelectionTools(
    /// The selection, as [`Draft::key`] names it.
    key: String,
    /// What a screen reader says the buttons act on.
    title: String,
) -> impl IntoView {
    let i18n = use_i18n();
    let draft = Draft::use_draft();
    let key = StoredValue::new(key);
    let title = StoredValue::new(title);
    let position = Signal::derive(move || key.with_value(|key| draft.position(key)).unwrap_or(0));
    let last = Signal::derive(move || draft.selections.with(Vec::len).saturating_sub(1));

    view! {
        <div class="selection-tools">
            <button
                type="button"
                class="icon-button"
                disabled=move || position.get() == 0
                aria-label=move || title.with_value(|title| t_string!(i18n, presentations.move_up, title = title).to_string())
                on:click=move |_| key.with_value(|key| draft.shift(key, true))
            >
                "↑"
            </button>
            <button
                type="button"
                class="icon-button"
                disabled=move || { position.get() >= last.get() }
                aria-label=move || title.with_value(|title| t_string!(i18n, presentations.move_down, title = title).to_string())
                on:click=move |_| key.with_value(|key| draft.shift(key, false))
            >
                "↓"
            </button>
            <button
                type="button"
                class="icon-button"
                aria-label=move || title.with_value(|title| t_string!(i18n, presentations.remove, title = title).to_string())
                on:click=move |_| key.with_value(|key| draft.remove(key))
            >
                "×"
            </button>
        </div>
    }
}
