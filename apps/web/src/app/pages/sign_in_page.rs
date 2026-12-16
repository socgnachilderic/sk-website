use leptos::html::Input;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::use_query_map;

use crate::app::layout::Desk;
use crate::app::routes::Page;
use crate::features::account::{
    AccessFailure, request_sign_in_code, sign_in_with_one_time_code, sign_in_with_passkey,
    sign_in_with_password, sign_in_with_recovery_code,
};
use crate::shared::browser;
use crate::shared::hydration::use_hydrated;
use crate::shared::i18n::{Lang, use_lang, use_messages};

/// How the person proves who they are, once they have named their account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Method {
    Password,
    Code,
    Passkey,
}

impl Method {
    const ALL: [Self; 3] = [Self::Password, Self::Code, Self::Passkey];

    fn code(self) -> &'static str {
        match self {
            Self::Password => "password",
            Self::Code => "code",
            Self::Passkey => "passkey",
        }
    }
}

/// The value typed in an input, empty before hydration.
fn value(input: NodeRef<Input>) -> String {
    input
        .get_untracked()
        .map(|input| input.value())
        .unwrap_or_default()
}

/// A server function's answer, its transport failure counted as unexpected.
fn flatten(result: Result<Result<(), AccessFailure>, ServerFnError>) -> Result<(), AccessFailure> {
    result.unwrap_or(Err(AccessFailure::Unexpected))
}

/// Ends a sign-in: a full load of the account, which the server renders with
/// the new session, or the reason it failed.
fn finish(
    result: Result<(), AccessFailure>,
    pending: RwSignal<bool>,
    failure: RwSignal<Option<AccessFailure>>,
    lang: Memo<Lang>,
) {
    pending.set(false);
    match result {
        Ok(()) => browser::go_to(Page::Account.path(lang.get_untracked())),
        Err(error) => failure.set(Some(error)),
    }
}

/// Signing in: an email address or a phone number, then a password, a code
/// received by email or text message, or a passkey. A printed recovery code
/// stands in for a lost device.
#[component]
pub(crate) fn SignInPage() -> impl IntoView {
    let t = use_messages();
    let query = use_query_map();
    // A refused sign-in link lands here with its reason.
    let failure = RwSignal::new(
        query
            .get_untracked()
            .get("link")
            .map(|reason| AccessFailure::from_link_reason(&reason)),
    );
    let pending = RwSignal::new(false);

    view! {
        <Desk title=|t| t.sign_in.title sheet=|t| t.sign_in.sheet>
            <section class="panel">
                <h1>{move || t.get().sign_in.heading}</h1>
                <p>{move || t.get().sign_in.body}</p>
                <CredentialsForm pending failure />
                <p class="failure" role="alert">
                    {move || failure.get().map(|failure| failure.message(t.get()))}
                </p>
                <RecoveryCodeForm pending failure />
            </section>
        </Desk>
    }
}

/// The identifier, the method, and what the method asks for. One form holds
/// the identifier and the password, so password managers recognise it and
/// offer to fill it.
#[component]
fn CredentialsForm(
    pending: RwSignal<bool>,
    failure: RwSignal<Option<AccessFailure>>,
) -> impl IntoView {
    let t = use_messages();
    let lang = use_lang();
    let method = RwSignal::new(Method::Password);
    let code_sent = RwSignal::new(false);
    let hydrated = use_hydrated();
    let busy = Signal::derive(move || pending.get() || !hydrated.get());
    let identifier = NodeRef::<Input>::new();
    let password = NodeRef::<Input>::new();
    let code = NodeRef::<Input>::new();

    let request_code = move || {
        let identifier = value(identifier);
        pending.set(true);
        failure.set(None);
        spawn_local(async move {
            let result = flatten(request_sign_in_code(identifier).await);
            pending.set(false);
            match result {
                Ok(()) => code_sent.set(true),
                Err(error) => failure.set(Some(error)),
            }
        });
    };
    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let chosen = method.get_untracked();
        if chosen == Method::Code && !code_sent.get_untracked() {
            request_code();
            return;
        }
        let (identifier, password, code) = (value(identifier), value(password), value(code));
        pending.set(true);
        failure.set(None);
        spawn_local(async move {
            let result = match chosen {
                Method::Password => flatten(sign_in_with_password(identifier, password).await),
                Method::Code => flatten(sign_in_with_one_time_code(identifier, code).await),
                Method::Passkey => sign_in_with_passkey(identifier).await,
            };
            finish(result, pending, failure, lang);
        });
    };
    let submit_label = move || {
        let t = t.get();
        match method.get() {
            Method::Passkey if pending.get() => t.sign_in.waiting,
            Method::Password => t.sign_in.password_button,
            Method::Code if code_sent.get() => t.sign_in.code_button,
            Method::Code => t.sign_in.request_code,
            Method::Passkey => t.sign_in.passkey_button,
        }
    };
    let entering_code = Signal::derive(move || method.get() == Method::Code && code_sent.get());

    view! {
        <form class="sign-in" on:submit=submit>
            <label for="identifier">{move || t.get().sign_in.identifier_label}</label>
            <input
                id="identifier"
                name="username"
                node_ref=identifier
                required
                autocomplete="username webauthn"
                autocapitalize="none"
                spellcheck="false"
                aria-describedby="identifier-hint"
                on:input=move |_| code_sent.set(false)
            />
            <small id="identifier-hint">{move || t.get().sign_in.identifier_hint}</small>
            <MethodPicker method failure />
            <Show when=move || method.get() == Method::Password>
                <label for="password">{move || t.get().sign_in.password_label}</label>
                <input
                    id="password"
                    name="password"
                    type="password"
                    node_ref=password
                    required
                    autocomplete="current-password"
                />
            </Show>
            <Show when=move || entering_code.get()>
                <CodeField code />
            </Show>
            <div class="sign-in-actions">
                <button class="btn" type="submit" disabled=busy>
                    {submit_label}
                </button>
                <Show when=move || entering_code.get()>
                    <button
                        class="link-button"
                        type="button"
                        disabled=busy
                        on:click=move |_| request_code()
                    >
                        {move || t.get().sign_in.resend_code}
                    </button>
                </Show>
            </div>
        </form>
    }
}

/// Where the code received goes, once it was sent.
#[component]
fn CodeField(code: NodeRef<Input>) -> impl IntoView {
    let t = use_messages();

    view! {
        <p class="done" role="status">{move || t.get().sign_in.code_sent}</p>
        <label for="one-time-code">{move || t.get().sign_in.code_label}</label>
        <input
            id="one-time-code"
            name="code"
            node_ref=code
            required
            inputmode="numeric"
            autocomplete="one-time-code"
            maxlength="7"
            placeholder="123456"
        />
    }
}

/// The three ways to prove who one is, as tabs over the rest of the form.
#[component]
fn MethodPicker(
    method: RwSignal<Method>,
    failure: RwSignal<Option<AccessFailure>>,
) -> impl IntoView {
    let t = use_messages();

    view! {
        <fieldset class="methods">
            {Method::ALL
                .into_iter()
                .enumerate()
                .map(|(index, choice)| {
                    let id = format!("method-{}", choice.code());
                    let target = id.clone();
                    view! {
                        <input
                            type="radio"
                            id=id
                            name="method"
                            value=choice.code()
                            prop:checked=move || method.get() == choice
                            on:change=move |_| {
                                method.set(choice);
                                failure.set(None);
                            }
                        />
                        <label for=target>{move || t.get().sign_in.methods[index]}</label>
                    }
                })
                .collect_view()}
        </fieldset>
    }
}

/// A printed recovery code, for the owner who lost their devices.
#[component]
fn RecoveryCodeForm(
    pending: RwSignal<bool>,
    failure: RwSignal<Option<AccessFailure>>,
) -> impl IntoView {
    let t = use_messages();
    let lang = use_lang();
    let hydrated = use_hydrated();
    let recovery = NodeRef::<Input>::new();
    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let typed = value(recovery);
        pending.set(true);
        failure.set(None);
        spawn_local(async move {
            finish(
                flatten(sign_in_with_recovery_code(typed).await),
                pending,
                failure,
                lang,
            );
        });
    };

    view! {
        <details class="recovery">
            <summary>{move || t.get().sign_in.recovery_summary}</summary>
            <form on:submit=submit>
                <label for="recovery-code">{move || t.get().sign_in.recovery_label}</label>
                <input
                    id="recovery-code"
                    name="recovery-code"
                    node_ref=recovery
                    required
                    autocomplete="off"
                    autocapitalize="characters"
                    spellcheck="false"
                    placeholder="XXXX-XXXX-XXXX"
                />
                <button
                    class="btn btn-ghost"
                    type="submit"
                    disabled=move || pending.get() || !hydrated.get()
                >
                    {move || t.get().sign_in.recovery_button}
                </button>
            </form>
        </details>
    }
}
