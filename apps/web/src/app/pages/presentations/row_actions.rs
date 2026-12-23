use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_icons::Icon;

use crate::app::pages::shelf::{ShelfButtons, Shelving};
use crate::features::presentations::duplicate_presentation;
use crate::features::shelf::ShelfPlace;
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{Toaster, Tooltip};
use crate::shared::hydration::use_hydrated;

/// Duplicates a presentation, or moves it to the archive, the trash or out
/// of them.
#[component]
pub(super) fn RowActions(
    id: String,
    title: String,
    place: ShelfPlace,
    shelving: Shelving,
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
            <ShelfButtons shelving id=id.get_value() name=title.get_value() place />
        </span>
    }
}
