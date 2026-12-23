use leptos::prelude::*;
use leptos::task::spawn_local;

use super::access_end::AccessEnd;
use crate::features::invitations::extend_invitation;
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{Alert, Toaster};
use crate::shared::hydration::use_hydrated;

/// A new end for an access, even one that was withdrawn or is over. Shown
/// in a dialog; `close` closes it once the access is extended.
#[component]
pub(super) fn ExtendForm(
    /// The invitation's id.
    id: String,
    recruiter: String,
    reload: Callback<()>,
    close: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let toaster = Toaster::use_toaster();
    let name = StoredValue::new(recruiter.clone());
    let hydrated = use_hydrated();
    let picker = format!("extend-{id}");
    let until = RwSignal::new(None);
    let pending = RwSignal::new(false);
    let failed = RwSignal::new(false);
    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();

        let Some(day) = until.get_untracked() else {
            return;
        };

        pending.set(true);
        failed.set(false);
        let call = extend_invitation(id.clone(), crate::shared::i18n::Date::iso(day));
        spawn_local(async move {
            let result = call.await;
            pending.set(false);
            failed.set(result.is_err());

            if result.is_ok() {
                let locale = i18n.get_locale_untracked();
                toaster.say(
                    td_string!(locale, invitations.extended, name = name.get_value()).to_string(),
                );
                close.run(());
                reload.run(());
            }
        });
    };

    view! {
        <form class="modal-form" on:submit=submit>
            <div class="field">
                <label for=picker.clone()>
                    {move || td_string!(i18n.get_locale(), invitations.extend_until, name = &recruiter).to_string()}
                </label>
                <AccessEnd id=picker value=until />
            </div>
            <Alert message=Signal::derive(move || failed.get().then(|| t_string!(i18n, invitations.extend_failed).to_owned())) />
            <footer class="modal-foot">
                <button class="btn btn-line" type="button" on:click=move |_| close.run(())>
                    {move || t_string!(i18n, presentations.cancel)}
                </button>
                <button
                    class="btn"
                    type="submit"
                    disabled=move || { pending.get() || !hydrated.get() || until.get().is_none() }
                >
                    {move || t_string!(i18n, invitations.extend)}
                </button>
            </footer>
        </form>
    }
}
