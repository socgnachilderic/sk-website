use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_icons::Icon;

use crate::features::invitations::revoke_invitation;
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{Assurance, ConfirmDialog, Toaster};
use crate::shared::hydration::use_hydrated;

/// Withdraws a recruiter's access, once confirmed: they can no longer read
/// what was sent. Extending the access opens it again.
#[component]
pub(super) fn RevokeAccess(
    id: String,
    /// The recruiter's name.
    name: String,
    reload: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let toaster = Toaster::use_toaster();
    let asking = RwSignal::new(false);
    let pending = RwSignal::new(false);
    let row = StoredValue::new((id, name));
    let revoke = Callback::new(move |()| {
        let locale = i18n.get_locale_untracked();
        let (id, name) = row.get_value();
        pending.set(true);
        spawn_local(async move {
            let result = revoke_invitation(id).await;
            pending.set(false);

            match result {
                Ok(()) => {
                    toaster.say(td_string!(locale, invitations.revoked, name = name).to_string());
                }
                Err(_) => toaster.fail(td_string!(locale, invitations.failed).to_owned()),
            }

            reload.run(());
        });
    });

    view! {
        <button
            class="btn btn-sm btn-line danger"
            type="button"
            aria-haspopup="dialog"
            disabled=move || pending.get() || !hydrated.get()
            on:click=move |_| asking.set(true)
        >
            <Icon icon=icondata_lu::LuBan />
            {move || t_string!(i18n, invitations.revoke)}
        </button>
        <ConfirmDialog
            open=asking
            id=row.with_value(|(id, _)| format!("revoke-dialog-{id}"))
            title=Signal::derive(move || {
                let name = row.with_value(|(_, name)| name.clone());
                t_string!(i18n, invitations.revoke_title, name = name).to_string()
            })
            lead=Signal::derive(move || t_string!(i18n, invitations.bulk_revoke_body).to_owned())
            confirm=Signal::derive(move || t_string!(i18n, invitations.revoke).to_owned())
            assurance=Signal::derive(|| Assurance::Answer)
            danger=true
            confirmed=revoke
        />
    }
}
