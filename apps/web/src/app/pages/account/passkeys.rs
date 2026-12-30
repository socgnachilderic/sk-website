use leptos::html::Input;
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::AccountResource;
use crate::features::account::{AccessFailure, PasskeyView, register_passkey, remove_passkey};
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::components::{Alert, Assurance, Card, ConfirmDialog, Dialog};
use crate::shared::hydration::use_hydrated;

/// The account's passkeys, and the dialog that adds one.
#[component]
pub(super) fn PasskeysCard(
    passkeys: Vec<PasskeyView>,
    account: AccountResource,
    /// Where what was done is told.
    notice: RwSignal<Option<String>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let open = RwSignal::new(false);
    // The passkey about to be removed: its identifier and its name.
    let chosen = RwSignal::new(None::<(String, String)>);
    let removing = RwSignal::new(false);
    let refused = RwSignal::new(None::<String>);
    let removed = Callback::new(move |()| {
        let Some((id, _)) = chosen.get_untracked() else {
            return;
        };

        refused.set(None);
        spawn_local(async move {
            match remove_passkey(id).await {
                Ok(()) => {
                    notice.set(Some(
                        td_string!(i18n.get_locale_untracked(), account.passkey_removed).to_owned(),
                    ));
                    account.refetch();
                }
                Err(error) => refused.set(Some(error.message(i18n.get_locale_untracked()))),
            }
        });
    });

    view! {
        <Card heading=|locale| td_string!(locale, account.passkeys_heading)>
            <ul class="passkeys">
                {passkeys
                    .into_iter()
                    .map(|passkey| {
                        let PasskeyView { id, name, created, last_used } = passkey;
                        let shown = name.clone();
                        let label = name.clone();
                        view! {
                            <li>
                                <b>{shown}</b>
                                <span>
                                    {move || t_string!(i18n, account.passkey_created, date = &created.written(i18n.get_locale())).to_string()}
                                </span>
                                <span>
                                    {move || match last_used {
                                        Some(day) => t_string!(i18n, account.passkey_used, date = &day.written(i18n.get_locale())).to_string(),
                                        None => t_string!(i18n, account.passkey_never_used).to_owned(),
                                    }}
                                </span>
                                <button
                                    class="btn btn-line"
                                    type="button"
                                    aria-haspopup="dialog"
                                    aria-label=move || t_string!(i18n, account.remove_named, name = &label).to_string()
                                    on:click=move |_| {
                                        chosen.set(Some((id.clone(), name.clone())));
                                        removing.set(true);
                                    }
                                >
                                    {move || t_string!(i18n, account.remove)}
                                </button>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
            <button class="btn btn-line" type="button" aria-haspopup="dialog" on:click=move |_| open.set(true)>
                {move || t_string!(i18n, account.add_passkey)}
            </button>
            <Dialog
                open
                id="passkey-dialog"
                title=Signal::derive(move || t_string!(i18n, account.add_passkey).to_owned())
                close_label=Signal::derive(move || t_string!(i18n, account.close).to_owned())
            >
                <PasskeyForm
                    label=|locale| td_string!(locale, account.create_passkey)
                    done=move |_| {
                        open.set(false);
                        notice.set(Some(td_string!(i18n.get_locale_untracked(), account.passkey_added).to_owned()));
                        account.refetch();
                    }
                    cancel=Callback::new(move |()| open.set(false))
                />
            </Dialog>
            <Alert message=refused />
            <ConfirmDialog
                open=removing
                id="remove-passkey"
                title=Signal::derive(move || {
                    let name = chosen.get().map(|(_, name)| name).unwrap_or_default();
                    t_string!(i18n, account.remove_title, name = name).to_string()
                })
                lead=Signal::derive(move || t_string!(i18n, account.remove_lead).to_owned())
                confirm=Signal::derive(move || t_string!(i18n, account.remove).to_owned())
                assurance=Signal::stored(Assurance::Answer)
                danger=true
                confirmed=removed
            />
        </Card>
    }
}

/// A device name and the button that registers a passkey under it; in a
/// dialog, `cancel` closes it.
#[component]
pub(super) fn PasskeyForm(
    label: fn(Locale) -> &'static str,
    done: impl Fn(Option<Vec<String>>) + Copy + Send + Sync + 'static,
    #[prop(optional)] cancel: Option<Callback<()>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let name = NodeRef::<Input>::new();
    let pending = RwSignal::new(false);
    let hydrated = use_hydrated();
    let failure = RwSignal::new(None::<AccessFailure>);
    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();

        let Some(value) = name.get_untracked().map(|input| input.value()) else {
            return;
        };

        pending.set(true);
        failure.set(None);
        spawn_local(async move {
            let result = register_passkey(value).await;
            pending.set(false);

            match result {
                Ok(codes) => done(codes),
                Err(error) => failure.set(Some(error)),
            }
        });
    };
    let in_dialog = cancel.is_some();

    view! {
        <form class=if in_dialog { "modal-form" } else { "passkey-form" } on:submit=submit>
            <div class="field">
                <label for="device-name">{move || t_string!(i18n, account.device_label)}</label>
                <input
                    id="device-name"
                    name="device"
                    node_ref=name
                    required
                    maxlength="60"
                    value=move || t_string!(i18n, account.device_default)
                />
            </div>
            <Alert message=Signal::derive(move || failure.get().map(|failure| failure.message(i18n.get_locale()))) />
            <footer class=if in_dialog { "modal-foot" } else { "form-actions" }>
                {cancel.map(|cancel| view! {
                    <button class="btn btn-line" type="button" on:click=move |_| cancel.run(())>
                        {move || t_string!(i18n, account.cancel)}
                    </button>
                })}
                <button class="btn" type="submit" disabled=move || pending.get() || !hydrated.get()>
                    {move || if pending.get() { t_string!(i18n, sign_in.waiting) } else { label(i18n.get_locale()) }}
                </button>
            </footer>
        </form>
    }
}
