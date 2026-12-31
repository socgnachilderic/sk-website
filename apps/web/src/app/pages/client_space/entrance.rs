use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::app::routes::Page;
use crate::features::account::sign_in_with_passkey;
use crate::features::clients::SendClientLink;
use crate::features::invitations::{EntryView, use_entry};
use crate::i18n::{t_string, use_i18n};
use crate::shared::browser;
use crate::shared::components::{Alert, Tone};
use crate::shared::hydration::use_hydrated;

/// The way into the space: the link just opened, else a link asked for by
/// email or a passkey. A client never has a password.
#[component]
pub(super) fn Entrance(entry: Option<EntryView>) -> impl IntoView {
    match entry {
        Some(entry) => view! { <Door entry /> }.into_any(),
        None => view! { <AskForLink /> }.into_any(),
    }
}

/// One click uses the link: a mail scanner that follows it does not.
#[component]
fn Door(entry: EntryView) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let pending = RwSignal::new(false);
    let refused = RwSignal::new(None::<String>);
    let enter = move |_| {
        pending.set(true);
        spawn_local(async move {
            if let Ok(path) = use_entry().await {
                // A full load: every resource follows the new session.
                browser::go_to(&path);
                return;
            }

            pending.set(false);
            refused.set(Some(t_string!(i18n, client_space.link_refused).to_owned()));
        });
    };
    view! {
        <section class="access-notice entry-panel">
            <h1>{move || t_string!(i18n, client_space.door_heading, name = &entry.first_name).to_string()}</h1>
            <p>{move || t_string!(i18n, client_space.door_body)}</p>
            <button class="btn" type="button" disabled=move || pending.get() || !hydrated.get() on:click=enter>
                {move || t_string!(i18n, client_space.enter)}
            </button>
            <Alert message=refused />
        </section>
    }
}

#[component]
fn AskForLink() -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let request = ServerAction::<SendClientLink>::new();
    let email = RwSignal::new(String::new());
    let pending = RwSignal::new(false);
    let refused = RwSignal::new(None::<String>);
    let sent = Signal::derive(move || {
        request
            .value()
            .with(|value| matches!(value, Some(Ok(()))))
            .then(|| t_string!(i18n, client_space.link_sent).to_owned())
    });
    let failure = Signal::derive(move || {
        refused.get().or_else(|| {
            request.value().with(|value| match value {
                Some(Err(error)) => Some(error.message(i18n.get_locale())),
                _ => None,
            })
        })
    });
    let with_passkey = move |_| {
        pending.set(true);
        refused.set(None);
        spawn_local(async move {
            match sign_in_with_passkey(email.get_untracked()).await {
                Ok(()) => browser::go_to(&Page::ClientSpace.path(i18n.get_locale_untracked())),
                Err(failure) => {
                    pending.set(false);
                    refused.set(Some(
                        failure.message(i18n.get_locale_untracked()).to_string(),
                    ));
                }
            }
        });
    };

    view! {
        <section class="access-notice client-door">
            <div class="door-told">
                <h1>{move || t_string!(i18n, client_space.heading)}</h1>
                <p>{move || t_string!(i18n, client_space.visitor_lead)}</p>
            </div>
            <div class="door-asks">
                <ActionForm action=request attr:class="modal-form">
                    <div class="field">
                        <label for="client-email">{move || t_string!(i18n, contact.email)}</label>
                        <input
                            id="client-email"
                            name="email"
                            type="email"
                            required
                            autocomplete="email webauthn"
                            spellcheck="false"
                            prop:value=move || email.get()
                            on:input=move |event| email.set(event_target_value(&event))
                        />
                    </div>
                    <div class="actions">
                        <button class="btn" type="submit" disabled=move || request.pending().get()>
                            {move || t_string!(i18n, client_space.ask_link)}
                        </button>
                        <button
                            class="btn btn-line"
                            type="button"
                            disabled=move || {
                                pending.get() || !hydrated.get() || email.with(|email| email.trim().is_empty())
                            }
                            on:click=with_passkey
                        >
                            {move || t_string!(i18n, client_space.use_passkey)}
                        </button>
                    </div>
                </ActionForm>
                <Alert tone=Tone::Success message=sent />
                <Alert message=failure />
                <p class="hint">
                    {move || t_string!(i18n, client_space.not_client)}
                    " "
                    <a class="pencil" href=move || Page::Contact.path(i18n.get_locale())>
                        {move || t_string!(i18n, client_space.describe)}
                    </a>
                </p>
            </div>
        </section>
    }
}
