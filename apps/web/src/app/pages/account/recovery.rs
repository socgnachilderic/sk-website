use leptos::prelude::*;
use leptos::task::spawn_local;

use super::AccountResource;
use crate::features::account::{AccessFailure, renew_recovery_codes};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::browser;
use crate::shared::components::{Alert, Card, Dialog};
use crate::shared::hydration::use_hydrated;

/// How many recovery codes are left, and the way to new ones: asked for
/// in a dialog first, since it voids those already printed.
#[component]
pub(super) fn RecoveryCard(
    unused_codes: usize,
    account: AccountResource,
    new_codes: RwSignal<Option<Vec<String>>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let asking = RwSignal::new(false);
    let pending = RwSignal::new(false);
    let failure = RwSignal::new(None::<AccessFailure>);
    let renew = move |_| {
        failure.set(None);
        pending.set(true);
        spawn_local(async move {
            let result = renew_recovery_codes()
                .await
                .unwrap_or(Err(AccessFailure::Unexpected));
            pending.set(false);

            match result {
                Ok(codes) => {
                    asking.set(false);
                    new_codes.set(Some(codes));
                    account.refetch();
                }
                Err(error) => failure.set(Some(error)),
            }
        });
    };

    view! {
        <Card heading=|locale| td_string!(locale, account.codes_heading)>
            <p>
                {move || t_string!(i18n, account.codes_left, count = &unused_codes.to_string()).to_string()}
            </p>
            <p class="hint">{move || t_string!(i18n, account.codes_warning)}</p>
            <button class="btn btn-line" type="button" aria-haspopup="dialog" on:click=move |_| asking.set(true)>
                {move || t_string!(i18n, account.renew_codes)}
            </button>
            <Dialog
                open=asking
                id="renew-dialog"
                title=Signal::derive(move || t_string!(i18n, account.renew_title).to_owned())
                lead=Signal::derive(move || t_string!(i18n, account.renew_body).to_owned())
                close_label=Signal::derive(move || t_string!(i18n, account.close).to_owned())
            >
                <div class="modal-form">
                    <Alert message=Signal::derive(move || failure.get().map(|failure| failure.message(i18n.get_locale()))) />
                    <footer class="modal-foot">
                        <button class="btn btn-line" type="button" on:click=move |_| asking.set(false)>
                            {move || t_string!(i18n, account.cancel)}
                        </button>
                        <button class="btn" type="button" disabled=move || pending.get() || !hydrated.get() on:click=renew>
                            {move || t_string!(i18n, account.renew_confirm)}
                        </button>
                    </footer>
                </div>
            </Dialog>
        </Card>
    }
}

/// Recovery codes just made: shown once, in a dialog, with a button to
/// print them.
#[component]
pub(super) fn RecoveryCodes(codes: RwSignal<Option<Vec<String>>>) -> impl IntoView {
    let i18n = use_i18n();
    let open = RwSignal::new(false);
    Effect::new(move |_| open.set(codes.with(Option::is_some)));
    // Closing the dialog forgets them: they are never shown again.
    Effect::new(move |previous: Option<bool>| {
        let shown = open.get();

        if previous == Some(true) && !shown {
            codes.set(None);
        }

        shown
    });

    view! {
        <Dialog
            open
            id="codes-dialog"
            title=Signal::derive(move || t_string!(i18n, account.new_codes_heading).to_owned())
            lead=Signal::derive(move || t_string!(i18n, account.new_codes_body).to_owned())
            close_label=Signal::derive(move || t_string!(i18n, account.close).to_owned())
        >
            <div class="modal-form codes">
                <ol>
                    {move || {
                        codes
                            .get()
                            .unwrap_or_default()
                            .into_iter()
                            .map(|code| view! { <li><code>{code}</code></li> })
                            .collect_view()
                    }}
                </ol>
                <footer class="modal-foot">
                    <button class="btn btn-line" type="button" on:click=move |_| open.set(false)>
                        {move || t_string!(i18n, account.close)}
                    </button>
                    <button class="btn" type="button" on:click=move |_| browser::print()>
                        {move || t_string!(i18n, account.print)}
                    </button>
                </footer>
            </div>
        </Dialog>
    }
}
