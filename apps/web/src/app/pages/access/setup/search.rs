//! Searching as one types: what to search for once typing pauses, and the
//! last results kept on screen while the next ones come, so the list never
//! blinks.

use leptos::prelude::*;
use leptos_use::signal_debounced;

use super::DEBOUNCE_MS;
use crate::shared::components::Choice;

/// What to search for: what is typed, once typing pauses; nothing while the
/// field only shows the choice picked, which needs no search.
pub(super) fn search_text(
    query: RwSignal<String>,
    picked: RwSignal<Option<Choice>>,
) -> Memo<Option<String>> {
    let typed: Signal<String> = signal_debounced(query, DEBOUNCE_MS);
    Memo::new(move |_| {
        let text = typed.get();
        let shows_pick =
            picked.with(|picked| picked.as_ref().is_some_and(|picked| picked.label == text));
        (!shows_pick).then_some(text)
    })
}

/// The results of a search, the last ones kept while the next are on their
/// way; and whether a search is under way.
pub(super) fn kept(
    results: LocalResource<Option<Vec<Choice>>>,
) -> (Signal<Vec<Choice>>, Signal<bool>) {
    let shown = RwSignal::new(Vec::new());
    Effect::new(move |_| {
        if let Some(Some(found)) = results.get() {
            shown.set(found);
        }
    });
    (
        shown.into(),
        Signal::derive(move || results.get().is_none()),
    )
}
