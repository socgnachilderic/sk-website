use leptos::html::Input;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::use_query_map;

use crate::app::layout::Desk;
use crate::app::routes::Page;
use crate::features::account::{AccessFailure, sign_in_with_code, sign_in_with_passkey};
use crate::shared::browser;
use crate::shared::hydration::use_hydrated;
use crate::shared::i18n::{use_lang, use_messages};

/// Signing in, for the owner only: with a passkey, or with a printed recovery
/// code when the devices are lost.
#[component]
pub(crate) fn SignInPage() -> impl IntoView {
    let t = use_messages();
    let lang = use_lang();
    let query = use_query_map();
    // A refused sign-in link lands here with its reason.
    let failure = RwSignal::new(
        query
            .get_untracked()
            .get("link")
            .map(|reason| AccessFailure::from_link_reason(&reason)),
    );
    let pending = RwSignal::new(false);
    let hydrated = use_hydrated();
    let busy = move || pending.get() || !hydrated.get();
    let code = NodeRef::<Input>::new();

    // A full load: the server renders the account with the new session.
    let signed_in = move || browser::go_to(Page::Account.path(lang.get_untracked()));
    let finish = move |result: Result<(), AccessFailure>| {
        pending.set(false);
        match result {
            Ok(()) => signed_in(),
            Err(error) => failure.set(Some(error)),
        }
    };
    let with_passkey = move |_| {
        pending.set(true);
        failure.set(None);
        spawn_local(async move { finish(sign_in_with_passkey().await) });
    };
    let with_code = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let Some(value) = code.get_untracked().map(|input| input.value()) else {
            return;
        };
        pending.set(true);
        failure.set(None);
        spawn_local(async move {
            let result = sign_in_with_code(value)
                .await
                .unwrap_or(Err(AccessFailure::Unexpected));
            finish(result);
        });
    };

    view! {
        <Desk title=|t| t.sign_in.title sheet=|t| t.sign_in.sheet>
            <section class="panel">
                <h1>{move || t.get().sign_in.heading}</h1>
                <p>{move || t.get().sign_in.body}</p>
                <button class="btn" type="button" on:click=with_passkey disabled=busy>
                    {move || {
                        if pending.get() {
                            t.get().sign_in.waiting
                        } else {
                            t.get().sign_in.passkey_button
                        }
                    }}
                </button>
                <p class="failure" role="alert">
                    {move || failure.get().map(|failure| failure.message(t.get()))}
                </p>
                <details class="recovery">
                    <summary>{move || t.get().sign_in.recovery_summary}</summary>
                    <form on:submit=with_code>
                        <label for="recovery-code">{move || t.get().sign_in.recovery_label}</label>
                        <input
                            id="recovery-code"
                            name="code"
                            node_ref=code
                            required
                            autocomplete="one-time-code"
                            autocapitalize="characters"
                            spellcheck="false"
                            placeholder="XXXX-XXXX-XXXX"
                        />
                        <button class="btn btn-ghost" type="submit" disabled=busy>
                            {move || t.get().sign_in.recovery_button}
                        </button>
                    </form>
                </details>
            </section>
        </Desk>
    }
}
