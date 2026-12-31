use leptos::html::Input;
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::features::account::{AccessFailure, set_password};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{Alert, Card, Dialog};
use crate::shared::hydration::use_hydrated;

/// Whether the account has a password, and the dialog that sets or
/// replaces it.
#[component]
pub(super) fn PasswordCard(
    has_password: bool,
    /// Where what was done is told.
    notice: RwSignal<Option<String>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let has_password = RwSignal::new(has_password);
    let open = RwSignal::new(false);

    view! {
        <Card heading=|locale| td_string!(locale, account.password_heading)>
            <p>
                {move || {
                    if has_password.get() { t_string!(i18n, account.password_set) } else { t_string!(i18n, account.password_none) }
                }}
            </p>
            <button class="btn btn-line" type="button" aria-haspopup="dialog" on:click=move |_| open.set(true)>
                {move || {
                    if has_password.get() { t_string!(i18n, account.change_password) } else { t_string!(i18n, account.set_password) }
                }}
            </button>
            <Dialog
                open
                id="password-dialog"
                title=Signal::derive(move || t_string!(i18n, account.password_heading).to_owned())
                close_label=Signal::derive(move || t_string!(i18n, account.close).to_owned())
            >
                <PasswordForm done=Callback::new(move |()| {
                    has_password.set(true);
                    notice.set(Some(td_string!(i18n.get_locale_untracked(), account.password_saved).to_owned()));
                    open.set(false);
                }) cancel=Callback::new(move |()| open.set(false)) />
            </Dialog>
        </Card>
    }
}

/// The new password, typed once: the browser's password manager keeps it.
#[component]
fn PasswordForm(done: Callback<()>, cancel: Callback<()>) -> impl IntoView {
    let i18n = use_i18n();
    let password = NodeRef::<Input>::new();
    let pending = RwSignal::new(false);
    let hydrated = use_hydrated();
    let failure = RwSignal::new(None::<AccessFailure>);
    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();

        let Some(input) = password.get_untracked() else {
            return;
        };

        let typed = input.value();
        pending.set(true);
        failure.set(None);
        spawn_local(async move {
            let result = set_password(typed)
                .await
                .unwrap_or(Err(AccessFailure::Unexpected));
            pending.set(false);

            match result {
                Ok(()) => done.run(()),
                Err(error) => failure.set(Some(error)),
            }
        });
    };

    view! {
        <form class="modal-form" on:submit=submit>
            <div class="field">
                <label for="new-password">{move || t_string!(i18n, account.password_label)}</label>
                <input
                    id="new-password"
                    name="new-password"
                    type="password"
                    node_ref=password
                    required
                    autofocus
                    minlength="12"
                    maxlength="128"
                    autocomplete="new-password"
                    aria-describedby="new-password-hint"
                />
                <small class="hint" id="new-password-hint">{move || t_string!(i18n, account.password_hint)}</small>
            </div>
            <Alert message=Signal::derive(move || failure.get().map(|failure| failure.message(i18n.get_locale()))) />
            <footer class="modal-foot">
                <button class="btn btn-line" type="button" on:click=move |_| cancel.run(())>
                    {move || t_string!(i18n, account.cancel)}
                </button>
                <button class="btn" type="submit" disabled=move || pending.get() || !hydrated.get()>
                    {move || t_string!(i18n, account.password_button)}
                </button>
            </footer>
        </form>
    }
}
