//! The editor saves by itself: shortly after the owner stops typing, the
//! presentation is saved as it stands, and the preview follows.

use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;

use super::Draft;
use crate::features::presentations::save_presentation;
use crate::shared::i18n::Moment;

/// How long the editor waits after the last change before saving.
const QUIET: Duration = Duration::from_millis(900);

/// Where saving stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Saving {
    /// Nothing changed since the editor opened.
    Idle,
    /// A change waits to be saved, or is being saved.
    Pending,
    Saved(Moment),
    Failed,
}

/// Saves the draft once it has been left alone for a moment. `reload` reads
/// the presentation again after its language changed: the choices are
/// named in it. Answers where saving stands and how many saves succeeded.
pub(super) fn autosave(draft: Draft, reload: Callback<()>) -> (RwSignal<Saving>, RwSignal<u32>) {
    let status = RwSignal::new(Saving::Idle);
    let saves = RwSignal::new(0_u32);
    let generation = StoredValue::new(0_u32);
    let save = move || {
        status.set(Saving::Pending);
        let language = draft.language.get_untracked();
        let hook = draft.hook.get_untracked();
        let call = save_presentation(
            draft.id.get_value(),
            language.clone(),
            draft.title.get_untracked(),
            (!hook.trim().is_empty()).then_some(hook),
            draft.selections.get_untracked(),
        );
        spawn_local(async move {
            let result = call.await;
            status.set(if result.is_ok() {
                Saving::Saved(Moment::now())
            } else {
                Saving::Failed
            });
            if result.is_ok() {
                saves.update(|saves| *saves += 1);
                if language != draft.saved_language.get_value() {
                    draft.saved_language.set_value(language);
                    reload.run(());
                }
            }
        });
    };
    Effect::new(move |opened: Option<()>| {
        draft.title.track();
        draft.language.track();
        draft.hook.track();
        draft.selections.track();
        draft.edits.track();
        if opened.is_none() {
            return;
        }
        generation.update_value(|generation| *generation += 1);
        let mine = generation.get_value();
        status.set(Saving::Pending);
        set_timeout(
            move || {
                if generation.get_value() == mine {
                    save();
                }
            },
            QUIET,
        );
    });
    (status, saves)
}
