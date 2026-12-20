use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_icons::Icon;

use super::list_state::ListState;
use crate::features::presentations::delete_presentation;
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::Toaster;

/// Removes the presentations ticked. Like a single removal, their rows go
/// away at once and the removal waits for its notification to end, so it
/// can be taken back.
#[component]
pub(super) fn BulkDelete(
    state: ListState,
    /// Called once the list has changed.
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let toaster = Toaster::use_toaster();
    let ListState {
        selection, hidden, ..
    } = state;

    let delete = move |_| {
        let locale = i18n.get_locale_untracked();
        let removed = selection.ticked();
        let count = removed.len();
        hidden.update(|hidden| hidden.extend(removed.iter().cloned()));
        selection.clear();
        // What runs later owns its own copies: the rows are gone.
        let show_again = move |again: &[String]| {
            hidden.update(|hidden| hidden.retain(|id| !again.contains(id)));
        };
        let undone = {
            let removed = removed.clone();
            move || show_again(&removed)
        };
        let act = move || {
            spawn_local(async move {
                let mut failed = Vec::new();
                for id in removed {
                    if delete_presentation(id.clone()).await.is_err() {
                        failed.push(id);
                    }
                }
                if !failed.is_empty() {
                    toaster.fail(td_string!(locale, presentations.failed).to_owned());
                    show_again(&failed);
                }
                changed.run(());
            });
        };
        toaster.defer(
            td_string!(locale, presentations.bulk_deleted, count = count).to_string(),
            act,
            undone,
        );
    };

    view! {
        <button class="btn btn-sm btn-line danger" type="button" on:click=delete>
            <Icon icon=icondata_lu::LuTrash2 />
            {move || t_string!(i18n, presentations.bulk_delete)}
        </button>
    }
}
