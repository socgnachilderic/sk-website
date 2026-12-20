use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_icons::Icon;

use crate::features::presentations::{delete_presentation, duplicate_presentation};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{Toaster, Tooltip};
use crate::shared::hydration::use_hydrated;

/// Duplicates a presentation or removes it. A removal takes the row away
/// at once and waits for its notification to end, so it can be taken back.
#[component]
pub(super) fn RowActions(
    id: String,
    title: String,
    /// Presentations whose removal waits for its notification to end.
    hidden: RwSignal<Vec<String>>,
    /// Called once the list has changed.
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let toaster = Toaster::use_toaster();
    let pending = RwSignal::new(false);
    let id = StoredValue::new(id);
    let title = StoredValue::new(title);

    let duplicate = move |_| {
        let locale = i18n.get_locale_untracked();
        let copy =
            td_string!(locale, presentations.copy_title, title = title.get_value()).to_string();
        pending.set(true);
        spawn_local(async move {
            let result = duplicate_presentation(id.get_value(), copy.clone()).await;
            pending.set(false);
            match result {
                Ok(_) => toaster
                    .say(td_string!(locale, presentations.duplicated, title = copy).to_string()),
                Err(_) => toaster.fail(td_string!(locale, presentations.failed).to_owned()),
            }
            changed.run(());
        });
    };
    let delete = move |_| {
        let locale = i18n.get_locale_untracked();
        let removed = id.get_value();
        hidden.update(|hidden| hidden.push(removed.clone()));
        // The row goes away now: what runs later owns its own copies.
        let show_again = {
            let removed = removed.clone();
            move || hidden.update(|hidden| hidden.retain(|id| *id != removed))
        };
        let act = {
            let show_again = show_again.clone();
            move || {
                spawn_local(async move {
                    if delete_presentation(removed).await.is_err() {
                        toaster.fail(td_string!(locale, presentations.failed).to_owned());
                        show_again();
                    }
                    changed.run(());
                });
            }
        };
        toaster.defer(
            td_string!(locale, presentations.deleted, title = title.get_value()).to_string(),
            act,
            show_again,
        );
    };

    view! {
        <span class="row-actions">
            <Tooltip text=move || t_string!(i18n, presentations.duplicate).to_owned()>
            <button
                type="button"
                class="ghost"
                aria-label=move || {
                    t_string!(i18n, presentations.duplicate_named, title = title.get_value()).to_string()
                }
                disabled=move || pending.get() || !hydrated.get()
                on:click=duplicate
            >
                <Icon icon=icondata_lu::LuCopy />
            </button>
            </Tooltip>
            <Tooltip text=move || t_string!(i18n, presentations.delete).to_owned()>
            <button
                type="button"
                class="ghost danger"
                aria-label=move || {
                    t_string!(i18n, presentations.delete_named, title = title.get_value()).to_string()
                }
                disabled=move || pending.get() || !hydrated.get()
                on:click=delete
            >
                <Icon icon=icondata_lu::LuTrash2 />
            </button>
            </Tooltip>
        </span>
    }
}
