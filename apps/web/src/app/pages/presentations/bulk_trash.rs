use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_icons::Icon;

use super::list_state::ListState;
use crate::features::presentations::shelve_presentation;
use crate::features::shelf::ShelfMove;
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{Assurance, ConfirmDialog, Toaster};
use crate::shared::hydration::use_hydrated;

/// Sends the presentations ticked to the trash, once confirmed; they wait
/// there thirty days, restorable one by one.
#[component]
pub(super) fn BulkTrash(
    state: ListState,
    /// Called once the list has changed.
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let toaster = Toaster::use_toaster();
    let asking = RwSignal::new(false);
    let ListState {
        selection, hidden, ..
    } = state;

    let trash = Callback::new(move |()| {
        let locale = i18n.get_locale_untracked();
        let moved = selection.ticked();
        let count = moved.len();
        hidden.update(|hidden| hidden.extend(moved.iter().cloned()));
        selection.clear();
        spawn_local(async move {
            let mut failed = Vec::new();

            for id in moved {
                if shelve_presentation(id.clone(), ShelfMove::Trash)
                    .await
                    .is_err()
                {
                    failed.push(id);
                }
            }

            if failed.is_empty() {
                toaster
                    .say(td_string!(locale, presentations.bulk_trashed, count = count).to_string());
            } else {
                toaster.fail(td_string!(locale, presentations.failed).to_owned());
                hidden.update(|hidden| hidden.retain(|id| !failed.contains(id)));
            }

            changed.run(());
        });
    });

    view! {
        <button
            class="btn btn-sm btn-line danger"
            type="button"
            aria-haspopup="dialog"
            disabled=move || !hydrated.get()
            on:click=move |_| asking.set(true)
        >
            <Icon icon=icondata_lu::LuTrash2 />
            {move || t_string!(i18n, presentations.bulk_trash)}
        </button>
        <ConfirmDialog
            open=asking
            id="bulk-trash"
            title=Signal::derive(move || {
                t_string!(i18n, presentations.bulk_trash_title, count = selection.count()).to_string()
            })
            lead=Signal::derive(move || t_string!(i18n, presentations.bulk_trash_body).to_owned())
            confirm=Signal::derive(move || t_string!(i18n, presentations.bulk_trash).to_owned())
            assurance=Signal::derive(|| Assurance::Answer)
            danger=true
            confirmed=trash
        />
    }
}
