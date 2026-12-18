use leptos::prelude::*;
use leptos::task::spawn_local;

use super::language_name;
use crate::app::routes::Detail;
use crate::features::presentations::{
    PresentationView, delete_presentation, duplicate_presentation,
};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::hydration::use_hydrated;

/// One presentation in the list: its title, language and size, and what can
/// be done with it. Removing it takes a second click.
#[component]
pub(super) fn PresentationRow(
    presentation: PresentationView,
    /// Called once the list has changed.
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let pending = RwSignal::new(false);
    let confirming = RwSignal::new(false);
    let failed = RwSignal::new(false);
    let PresentationView {
        id,
        language,
        title,
        selections,
        ..
    } = presentation;
    let count = selections.len();
    let edit = {
        let id = id.clone();
        move || Detail::AdminPresentation.path(i18n.get_locale(), &id)
    };

    let duplicate = {
        let id = id.clone();
        let title = title.clone();
        move |_| {
            let copy = td_string!(
                i18n.get_locale_untracked(),
                presentations.copy_title,
                title = &title
            )
            .to_string();
            let id = id.clone();
            pending.set(true);
            spawn_local(async move {
                let result = duplicate_presentation(id, copy).await;
                pending.set(false);
                failed.set(result.is_err());
                changed.run(());
            });
        }
    };
    let delete = move |_| {
        if !confirming.get_untracked() {
            confirming.set(true);
            return;
        }
        let id = id.clone();
        pending.set(true);
        spawn_local(async move {
            let result = delete_presentation(id).await;
            pending.set(false);
            failed.set(result.is_err());
            changed.run(());
        });
    };

    view! {
        <li class="presentation-row">
            <a class="presentation-title" href=edit>{title}</a>
            <span class="presentation-facts">
                {move || language_name(i18n.get_locale(), &language)}
                " · "
                {move || t_string!(i18n, presentations.count, count = count).to_string()}
            </span>
            <span class="presentation-actions">
                <button
                    type="button"
                    class="link-button"
                    disabled=move || pending.get() || !hydrated.get()
                    on:click=duplicate
                >
                    {move || t_string!(i18n, presentations.duplicate)}
                </button>
                <button
                    type="button"
                    class="link-button danger"
                    disabled=move || pending.get() || !hydrated.get()
                    on:click=delete
                    on:blur=move |_| confirming.set(false)
                >
                    {move || {
                        if confirming.get() {
                            t_string!(i18n, presentations.confirm_delete)
                        } else {
                            t_string!(i18n, presentations.delete)
                        }
                    }}
                </button>
            </span>
            <p class="failure" role="alert">
                {move || failed.get().then(|| t_string!(i18n, presentations.failed))}
            </p>
        </li>
    }
}
