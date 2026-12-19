use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_icons::Icon;

use crate::features::presentations::{delete_presentation, duplicate_presentation};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::hydration::use_hydrated;

/// Duplicates a presentation or removes it; removing takes a second click,
/// which the button asks for in words.
#[component]
pub(super) fn RowActions(
    id: String,
    title: String,
    /// Called once the list has changed.
    changed: Callback<()>,
    /// Set when an action failed.
    failed: RwSignal<bool>,
) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let pending = RwSignal::new(false);
    let confirming = RwSignal::new(false);
    let id = StoredValue::new(id);
    let title = StoredValue::new(title);
    let finish = move |result: Result<_, ServerFnError>| {
        pending.set(false);
        failed.set(result.is_err());
        changed.run(());
    };

    let duplicate = move |_| {
        let copy = td_string!(
            i18n.get_locale_untracked(),
            presentations.copy_title,
            title = title.get_value()
        )
        .to_string();
        pending.set(true);
        spawn_local(async move {
            finish(duplicate_presentation(id.get_value(), copy).await.map(drop));
        });
    };
    let delete = move |_| {
        if !confirming.get_untracked() {
            confirming.set(true);
            return;
        }
        pending.set(true);
        spawn_local(async move {
            finish(delete_presentation(id.get_value()).await.map(drop));
        });
    };

    view! {
        <span class="row-actions">
            <button
                type="button"
                class="ghost"
                title=move || t_string!(i18n, presentations.duplicate)
                aria-label=move || {
                    t_string!(i18n, presentations.duplicate_named, title = title.get_value()).to_string()
                }
                disabled=move || pending.get() || !hydrated.get()
                on:click=duplicate
            >
                <Icon icon=icondata_lu::LuCopy />
            </button>
            <button
                type="button"
                class="ghost danger"
                class:confirming=move || confirming.get()
                title=move || t_string!(i18n, presentations.delete)
                aria-label=move || {
                    if confirming.get() {
                        t_string!(i18n, presentations.confirm_delete).to_owned()
                    } else {
                        t_string!(i18n, presentations.delete_named, title = title.get_value()).to_string()
                    }
                }
                disabled=move || pending.get() || !hydrated.get()
                on:click=delete
                on:blur=move |_| confirming.set(false)
            >
                <Icon icon=icondata_lu::LuTrash2 />
                <span class="confirm-label" aria-hidden="true">
                    {move || confirming.get().then(|| t_string!(i18n, presentations.confirm_delete))}
                </span>
            </button>
        </span>
    }
}
