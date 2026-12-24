//! The editor saves by itself: shortly after the owner stops typing, the
//! presentation is saved as it stands, and the preview follows.

use leptos::prelude::*;
use leptos::task::spawn_local;

use super::Draft;
use crate::features::presentations::save_presentation;
use crate::shared::saving::{Quiet, Saving};

/// Saves the draft once it has been left alone for a moment. `reload` reads
/// the presentation again after its language changed: the choices are
/// named in it. Answers where saving stands and how many saves succeeded.
pub(super) fn autosave(draft: Draft, reload: Callback<()>) -> (RwSignal<Saving>, RwSignal<u32>) {
    let status = RwSignal::new(Saving::Clean);
    let saves = RwSignal::new(0_u32);
    let save = move || {
        status.set(Saving::Pending);
        let language = draft.chosen_language();
        let hook = draft.hook.get_untracked();
        let call = save_presentation(
            draft.id.get_value(),
            language,
            draft.title.get_untracked(),
            (!hook.trim().is_empty()).then_some(hook),
            draft.selections.get_untracked(),
        );
        spawn_local(async move {
            let result = call.await;
            status.set(Saving::after(&result));

            if result.is_ok() {
                saves.update(|saves| *saves += 1);

                if language != draft.saved_language.get_value() {
                    draft.saved_language.set_value(language);
                    reload.run(());
                }
            }
        });
    };
    let watch = move || {
        draft.title.track();
        draft.language.track();
        draft.hook.track();
        draft.selections.track();
        draft.edits.track();
    };
    Quiet::new().save_after(watch, status, save);
    (status, saves)
}
