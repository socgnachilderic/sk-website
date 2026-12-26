use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_icons::Icon;

use crate::app::pages::entry::{Form, PersonFields};
use crate::features::clients::{PersonEntry, invite_member};
use crate::i18n::{t_string, use_i18n};
use crate::shared::components::{Alert, Dialog};
use crate::shared::hydration::use_hydrated;

/// The button inviting a colleague, and its form in a dialog.
#[component]
pub(super) fn InviteColleague(organisation: String, changed: Callback<()>) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let open = RwSignal::new(false);
    let id = format!("invite-{organisation}");
    let organisation = StoredValue::new(organisation);

    view! {
        <button
            class="btn btn-line"
            type="button"
            aria-haspopup="dialog"
            disabled=move || !hydrated.get()
            on:click=move |_| open.set(true)
        >
            <Icon icon=icondata_lu::LuPlus />
            {move || t_string!(i18n, client_space.invite)}
        </button>
        <Dialog
            open
            id
            title=Signal::derive(move || t_string!(i18n, client_space.invite).to_owned())
            lead=Signal::derive(move || t_string!(i18n, client_space.invite_lead).to_owned())
            close_label=Signal::derive(move || t_string!(i18n, admin.close).to_owned())
        >
            <InviteForm organisation=organisation.get_value() open changed />
        </Dialog>
    }
}

#[component]
fn InviteForm(organisation: String, open: RwSignal<bool>, changed: Callback<()>) -> impl IntoView {
    let i18n = use_i18n();
    let form = Form::new(PersonEntry::default(), i18n.get_locale_untracked());
    let pending = RwSignal::new(false);
    let refused = RwSignal::new(None::<String>);
    let organisation = StoredValue::new(organisation);
    let invite = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        pending.set(true);
        refused.set(None);
        spawn_local(async move {
            let locale = i18n.get_locale_untracked();
            let person = form.values.get_untracked();
            let invited = invite_member(organisation.get_value(), person, locale).await;
            pending.try_set(false);

            match invited {
                Ok(()) => {
                    open.set(false);
                    changed.run(());
                }
                Err(error) => {
                    refused.try_set(Some(error.message(locale)));
                }
            }
        });
    };
    view! {
        <form class="modal-form" on:submit=invite>
            <PersonFields form id="colleague" />
            <Alert message=refused />
            <footer class="modal-foot">
                <button class="btn btn-line" type="button" on:click=move |_| open.set(false)>
                    {move || t_string!(i18n, admin.cancel)}
                </button>
                <button class="btn" type="submit" disabled=move || pending.get()>
                    {move || t_string!(i18n, client_space.send_invitation)}
                </button>
            </footer>
        </form>
    }
}
