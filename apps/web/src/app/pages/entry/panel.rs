use leptos::prelude::*;
use leptos::task::spawn_local;

use super::{Entries, Form, Managed};
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::components::{Alert, Assurance, ConfirmDialog, Drawer, Toaster};
use crate::shared::hydration::use_hydrated;

/// The side panel an entry is written in, and the question asked before one
/// is removed. The page keeps them outside its `Transition`.
#[component]
pub(crate) fn EntryPanel<T: Managed>(
    entries: Entries<T>,
    /// Names the panel, unique in the page.
    id: &'static str,
    /// The entry's fields.
    fields: Callback<Form<T>, AnyView>,
) -> impl IntoView {
    let i18n = use_i18n();
    let title = Signal::derive(move || {
        let locale = i18n.get_locale();
        entries.editing.with(|entry| {
            entry
                .as_ref()
                .map_or_else(String::new, |entry| entry.heading(locale).to_owned())
        })
    });
    view! {
        <Drawer
            open=entries.open
            id=id
            title
            close_label=Signal::derive(move || t_string!(i18n, admin.close).to_owned())
        >
            // Drawn anew for each entry, so its fields start from it.
            {move || entries.editing.get().map(|entry| view! { <EntryForm entries entry fields /> })}
        </Drawer>
        <RemoveDialog entries id=format!("{id}-remove") />
    }
}

#[component]
fn EntryForm<T: Managed>(
    entries: Entries<T>,
    entry: T,
    fields: Callback<Form<T>, AnyView>,
) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let toaster = Toaster::use_toaster();
    let form = Form::new(entry, i18n.get_locale_untracked());
    let pending = RwSignal::new(false);
    let refused = RwSignal::new(None::<String>);
    let save = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let locale = i18n.get_locale_untracked();
        let entry = form.values.get_untracked();

        // The other language may lack what this one has: show it.
        if let Some(missing) = entry.missing() {
            form.language.set(missing.code().to_owned());
            refused.set(Some(incomplete(locale, missing)));
            return;
        }

        pending.set(true);
        refused.set(None);
        spawn_local(async move {
            let name = entry.name(locale);
            let saved = entry.save().await;
            pending.try_set(false);

            match saved {
                Ok(()) => {
                    toaster.say(td_string!(locale, entry.saved, name = name).to_string());
                    entries.open.set(false);
                    entries.changed.run(());
                }
                Err(error) => {
                    refused.try_set(Some(error.message(locale)));
                }
            }
        });
    };

    view! {
        <form on:submit=save>
            {fields.run(form)}
            <Alert message=refused />
            <footer class="side-panel-foot">
                <button class="btn btn-line" type="button" on:click=move |_| entries.open.set(false)>
                    {move || t_string!(i18n, entry.cancel)}
                </button>
                <button class="btn" type="submit" disabled=move || pending.get() || !hydrated.get()>
                    {move || t_string!(i18n, entry.save)}
                </button>
            </footer>
        </form>
    }
}

pub(crate) fn incomplete(locale: Locale, missing: Locale) -> String {
    match missing {
        Locale::fr => td_string!(locale, entry.missing_french),
        Locale::en => td_string!(locale, entry.missing_english),
    }
    .to_owned()
}

/// Nothing brings an entry back, so its name is typed first.
#[component]
fn RemoveDialog<T: Managed>(entries: Entries<T>, id: String) -> impl IntoView {
    let i18n = use_i18n();
    let toaster = Toaster::use_toaster();
    let named = move || {
        let locale = i18n.get_locale();
        entries.removing.with(|entry| {
            entry
                .as_ref()
                .map_or_else(String::new, |entry| entry.name(locale))
        })
    };
    let remove = Callback::new(move |()| {
        let locale = i18n.get_locale_untracked();

        let Some(entry) = entries.removing.get_untracked() else {
            return;
        };

        let Some(id) = entry.id().map(str::to_owned) else {
            return;
        };

        spawn_local(async move {
            match T::remove(id).await {
                Ok(()) => {
                    let name = entry.name(locale);
                    toaster.say(td_string!(locale, entry.removed, name = name).to_string());
                    entries.changed.run(());
                }
                Err(error) => toaster.fail(error.message(locale)),
            }
        });
    });
    view! {
        <ConfirmDialog
            open=entries.asking
            id
            title=Signal::derive(move || t_string!(i18n, entry.remove_title, name = named()).to_string())
            lead=Signal::derive(move || t_string!(i18n, entry.remove_lead).to_owned())
            confirm=Signal::derive(move || t_string!(i18n, entry.remove).to_owned())
            assurance=Signal::derive(move || Assurance::Typed(named()))
            danger=true
            confirmed=remove
        />
    }
}
