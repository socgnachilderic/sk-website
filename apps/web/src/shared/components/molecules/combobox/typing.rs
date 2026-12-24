//! Searching as one types: what to search for once typing pauses, and the
//! last results kept on screen while the next ones come, so the list never
//! blinks.

use leptos::prelude::*;
use leptos_use::signal_debounced;

use super::Choice;

/// How long typing pauses before a field searches.
pub(crate) const TYPING_PAUSE_MS: f64 = 250.0;

/// What to search for: what is typed, once typing pauses; nothing while the
/// field only shows the choice picked, which needs no search.
pub(crate) fn search_text(
    query: RwSignal<String>,
    picked: RwSignal<Option<Choice>>,
) -> Memo<Option<String>> {
    let typed: Signal<String> = signal_debounced(query, TYPING_PAUSE_MS);
    Memo::new(move |_| {
        let text = typed.get();
        let shows_pick =
            picked.with(|picked| picked.as_ref().is_some_and(|picked| picked.label == text));
        (!shows_pick).then_some(text)
    })
}

/// The results of a search, the last ones kept while the next are on their
/// way; and whether a search is under way.
///
/// Both are told by an effect, in the browser only: read in a page the server
/// draws, a `LocalResource` sometimes made it give up the page around it.
pub(crate) fn kept_results<T: Clone + Send + Sync + 'static>(
    results: LocalResource<Option<Vec<T>>>,
) -> (Signal<Vec<T>>, Signal<bool>) {
    let shown = RwSignal::new(Vec::new());
    let searching = RwSignal::new(true);
    Effect::new(move |_| {
        let found = results.get();
        searching.set(found.is_none());

        if let Some(Some(found)) = found {
            shown.set(found);
        }
    });
    (shown.into(), searching.into())
}
