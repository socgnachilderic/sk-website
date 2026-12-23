use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_icons::Icon;

use crate::app::pages::lists::Selection;
use crate::features::invitations::revoke_invitation;
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{Dialog, Toaster};
use crate::shared::hydration::use_hydrated;

/// Cuts off the accesses ticked, once confirmed: a recruiter cut off can
/// no longer read, so it is asked first.
#[component]
pub(super) fn BulkRevoke(selection: Selection, reload: Callback<()>) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let toaster = Toaster::use_toaster();
    let asking = RwSignal::new(false);
    let pending = RwSignal::new(false);

    let revoke = move |_| {
        let locale = i18n.get_locale_untracked();
        let ticked = selection.ticked();
        let count = ticked.len();
        pending.set(true);
        spawn_local(async move {
            let mut failed = 0;

            for id in ticked {
                if revoke_invitation(id).await.is_err() {
                    failed += 1;
                }
            }

            pending.set(false);
            asking.set(false);

            if failed == 0 {
                toaster
                    .say(td_string!(locale, invitations.bulk_revoked, count = count).to_string());
            } else {
                toaster.fail(td_string!(locale, invitations.bulk_failed).to_owned());
            }

            selection.clear();
            reload.run(());
        });
    };

    view! {
        <button class="btn btn-sm btn-line danger" type="button" aria-haspopup="dialog" on:click=move |_| asking.set(true)>
            <Icon icon=icondata_lu::LuUserX />
            {move || t_string!(i18n, invitations.bulk_revoke)}
        </button>
        <Dialog
            open=asking
            id="bulk-revoke"
            title=Signal::derive(move || {
                t_string!(i18n, invitations.bulk_revoke_title, count = selection.count()).to_string()
            })
            lead=Signal::derive(move || t_string!(i18n, invitations.bulk_revoke_body).to_owned())
            close_label=Signal::derive(move || t_string!(i18n, admin.close).to_owned())
        >
            <div class="modal-form">
                <footer class="modal-foot">
                    <button class="btn btn-line" type="button" on:click=move |_| asking.set(false)>
                        {move || t_string!(i18n, admin.cancel)}
                    </button>
                    <button class="btn" type="button" disabled=move || pending.get() || !hydrated.get() on:click=revoke>
                        {move || t_string!(i18n, invitations.bulk_revoke)}
                    </button>
                </footer>
            </div>
        </Dialog>
    }
}
