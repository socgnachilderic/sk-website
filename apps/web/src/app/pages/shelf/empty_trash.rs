use std::future::Future;

use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_icons::Icon;

use super::{ShelfKind, words};
use crate::i18n::{t_string, use_i18n};
use crate::shared::components::{Assurance, ConfirmDialog, Toaster};
use crate::shared::error::AppError;
use crate::shared::hydration::use_hydrated;

/// Empties a list's trash at once, once the owner typed the word that says
/// so: nothing of it can be restored.
#[component]
pub(crate) fn EmptyTrashButton<F, Fut>(
    kind: ShelfKind,
    /// How many items the trash holds.
    count: usize,
    /// Empties it; answers how many were deleted.
    empty: F,
    /// Called once the list has changed.
    changed: Callback<()>,
) -> impl IntoView
where
    F: Fn() -> Fut + Copy + Send + Sync + 'static,
    Fut: Future<Output = Result<usize, AppError>> + 'static,
{
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let toaster = Toaster::use_toaster();
    let open = RwSignal::new(false);
    let confirmed = Callback::new(move |()| {
        let locale = i18n.get_locale_untracked();
        spawn_local(async move {
            match empty().await {
                Ok(deleted) => toaster.say(words::emptied(locale, kind, deleted)),
                Err(_) => toaster.fail(words::failed(locale)),
            }

            changed.run(());
        });
    });
    view! {
        <button
            class="btn btn-sm btn-line danger"
            type="button"
            aria-haspopup="dialog"
            disabled=move || { !hydrated.get() || count == 0 }
            on:click=move |_| open.set(true)
        >
            <Icon icon=icondata_lu::LuTrash />
            {move || t_string!(i18n, shelf.empty)}
        </button>
        <ConfirmDialog
            open
            id="empty-trash"
            title=Signal::derive(move || words::emptying(i18n.get_locale(), kind, count).0)
            lead=Signal::derive(move || words::emptying(i18n.get_locale(), kind, count).1)
            confirm=Signal::derive(move || t_string!(i18n, shelf.empty).to_owned())
            assurance=Signal::derive(move || {
                Assurance::Typed(t_string!(i18n, shelf.empty_word).to_owned())
            })
            danger=true
            confirmed
        />
    }
}
