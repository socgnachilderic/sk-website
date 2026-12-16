//! The way into the administration, under `/admin/auth`: signing in, a sheet
//! with the form beside tracing paper where the sign-in is drawn as a
//! sequence diagram while it happens, and the setup while the site has no
//! owner. A signed-in visitor finds no form here until they sign out.

mod sequence;
mod setup;

use std::time::Duration;

use icondata_lu::{
    LuAtSign, LuEye, LuEyeOff, LuFingerprint, LuKeyRound, LuLifeBuoy, LuMail, LuSmartphone,
};
use leptos::html::Input;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_icons::Icon;
use leptos_router::components::Redirect;
use leptos_router::hooks::use_query_map;

use crate::app::layout::Desk;
use crate::app::routes::Page;
use crate::features::account::{
    AccessFailure, request_sign_in_code, sign_in_with_one_time_code, sign_in_with_passkey,
    sign_in_with_password, sign_in_with_recovery_code, signed_in_already,
};
use crate::i18n::{Locale, scope_locale, t_string, td_string, use_i18n};
use crate::shared::browser;
use crate::shared::components::ArrowIcon;
use crate::shared::hydration::use_hydrated;
use sequence::{Script, Sequence, Trace};
pub(crate) use setup::SetUpPage;

/// How the person proves who they are, once they have named their account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Method {
    Password,
    Code,
    Passkey,
}

impl Method {
    const ALL: [Self; 3] = [Self::Password, Self::Code, Self::Passkey];

    fn label(self, locale: Locale) -> &'static str {
        match self {
            Self::Password => td_string!(locale, sign_in.methods.password),
            Self::Code => td_string!(locale, sign_in.methods.code),
            Self::Passkey => td_string!(locale, sign_in.methods.passkey),
        }
    }

    fn code(self) -> &'static str {
        match self {
            Self::Password => "password",
            Self::Code => "code",
            Self::Passkey => "passkey",
        }
    }

    fn icon(self) -> icondata_core::Icon {
        match self {
            Self::Password => LuKeyRound,
            Self::Code => LuMail,
            Self::Passkey => LuFingerprint,
        }
    }
}

/// Where a sign-in stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Progress {
    Idle,
    Asking,
    Refused,
    Granted,
}

/// What the form and the drawing share.
#[derive(Debug, Clone, Copy)]
struct SignIn {
    method: RwSignal<Method>,
    pending: RwSignal<bool>,
    failure: RwSignal<Option<AccessFailure>>,
    granted: RwSignal<bool>,
    code_sent: RwSignal<bool>,
    identifier: RwSignal<String>,
}

impl SignIn {
    fn progress(self) -> Progress {
        if self.granted.get() {
            Progress::Granted
        } else if self.pending.get() {
            Progress::Asking
        } else if self.failure.get().is_some() {
            Progress::Refused
        } else {
            Progress::Idle
        }
    }

    fn trace(self) -> Trace {
        let method = self.method.get();
        Trace::of(
            method,
            self.progress(),
            !self.identifier.get().trim().is_empty(),
            method == Method::Code && self.code_sent.get(),
        )
    }

    fn start(self) {
        self.pending.set(true);
        self.failure.set(None);
    }

    /// Ends a sign-in: the last arrow is drawn, then the account loads in
    /// full, rendered by the server with the new session. Or the reason it
    /// failed.
    fn finish(self, result: Result<(), AccessFailure>, locale: Locale) {
        self.pending.set(false);
        match result {
            Ok(()) => {
                self.granted.set(true);
                let account = Page::Account.path(locale);
                set_timeout(move || browser::go_to(account), Duration::from_millis(650));
            }
            Err(error) => self.failure.set(Some(error)),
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

/// Signing in: an email address or a phone number, then a password, a code
/// received by email or text message, or a passkey. A printed recovery code
/// stands in for a lost device.
#[component]
pub(crate) fn SignInPage() -> impl IntoView {
    let i18n = use_i18n();
    let query = use_query_map();
    let sign_in = SignIn {
        method: RwSignal::new(Method::Password),
        pending: RwSignal::new(false),
        // A refused sign-in link lands here with its reason.
        failure: RwSignal::new(
            query
                .get_untracked()
                .get("link")
                .map(|reason| AccessFailure::from_link_reason(&reason)),
        ),
        granted: RwSignal::new(false),
        code_sent: RwSignal::new(false),
        identifier: RwSignal::new(String::new()),
    };
    let script = Signal::derive(move || Script::SignIn(sign_in.method.get()));
    let trace = Signal::derive(move || sign_in.trace());
    let session = Resource::new(
        || (),
        move |()| signed_in_already(i18n.get_locale_untracked().code().to_owned()),
    );

    view! {
        <Desk
            title=|locale, name| td_string!(locale, sign_in.title, name = name).to_string()
            sheet=|locale| td_string!(locale, sign_in.sheet)
        >
            <Suspense>
                {move || Suspend::new(async move {
                    // The server already redirected a page it rendered.
                    if session.await.unwrap_or(false) {
                        let account = Page::Account.path(i18n.get_locale_untracked());
                        return view! { <Redirect path=account /> }.into_any();
                    }
                    view! {
            <section class="access">
                <div class="access-sheet">
                    <h1>{move || t_string!(i18n, sign_in.heading)}</h1>
                    <p class="access-lede">{move || t_string!(i18n, sign_in.body)}</p>
                    <CredentialsForm sign_in />
                    <p class="failure" role="alert">
                        {move || sign_in.failure.get().map(|failure| failure.message(i18n.get_locale()))}
                    </p>
                    <RecoveryCodeForm sign_in />
                </div>
                <div class="access-trace">
                    <TornEdge />
                    <Sequence script trace />
                </div>
            </section>
                    }
                        .into_any()
                })}
            </Suspense>
        </Desk>
    }
}

/// `/admin`: the account, which leads a visitor to signing in, and to the
/// setup while the site has no owner.
#[component]
pub(crate) fn AdminEntrance() -> impl IntoView {
    let i18n = use_i18n();
    view! { <Redirect path=Page::Account.path(i18n.get_locale_untracked()) /> }
}

/// Where the sheet is torn from the tracing paper, along a pencil line.
#[component]
fn TornEdge() -> impl IntoView {
    view! {
        <svg class="torn-edge" viewBox="0 0 28 400" preserveAspectRatio="none" aria-hidden="true">
            <path class="paper" d="M0 0H12C22 34 4 70 13 110S24 182 11 226 3 300 15 342 10 386 12 400H0Z" />
            <path class="pencil" d="M12 0C22 34 4 70 13 110S24 182 11 226 3 300 15 342 10 386 12 400" />
        </svg>
    }
}

/// The identifier, the method, and what the method asks for. One form holds
/// the identifier and the password, so password managers recognise it and
/// offer to fill it.
#[component]
fn CredentialsForm(sign_in: SignIn) -> impl IntoView {
    let i18n = use_i18n();
    let SignIn {
        method,
        pending,
        failure,
        code_sent,
        ..
    } = sign_in;
    let hydrated = use_hydrated();
    let busy = Signal::derive(move || pending.get() || !hydrated.get() || sign_in.granted.get());
    let identifier = NodeRef::<Input>::new();
    let password = NodeRef::<Input>::new();
    let code = NodeRef::<Input>::new();

    let request_code = move || {
        let identifier = value(identifier);
        sign_in.start();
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
        sign_in.start();
        spawn_local(async move {
            let result = match chosen {
                Method::Password => flatten(sign_in_with_password(identifier, password).await),
                Method::Code => flatten(sign_in_with_one_time_code(identifier, code).await),
                Method::Passkey => sign_in_with_passkey(identifier).await,
            };
            sign_in.finish(result, i18n.get_locale_untracked());
        });
    };
    let submit_label = move || {
        let locale = scope_locale!(i18n.get_locale(), sign_in);
        match method.get() {
            _ if sign_in.granted.get() => td_string!(locale, granted),
            Method::Passkey if pending.get() => td_string!(locale, waiting),
            Method::Password => td_string!(locale, password_button),
            Method::Code if code_sent.get() => td_string!(locale, code_button),
            Method::Code => td_string!(locale, request_code),
            Method::Passkey => td_string!(locale, passkey_button),
        }
    };
    let entering_code = Signal::derive(move || method.get() == Method::Code && code_sent.get());

    view! {
        <form class="sign-in" on:submit=submit>
            <IdentifierField input=identifier sign_in />
            <MethodPicker sign_in />
            <Show when=move || method.get() == Method::Password>
                <PasswordField input=password />
            </Show>
            <Show when=move || entering_code.get()>
                <CodeField input=code />
            </Show>
            <div class="sign-in-actions">
                <button class="btn" type="submit" disabled=busy>
                    {submit_label}
                    <ArrowIcon />
                </button>
                <Show when=move || entering_code.get()>
                    <button
                        class="link-button"
                        type="button"
                        disabled=busy
                        on:click=move |_| request_code()
                    >
                        {move || t_string!(i18n, sign_in.resend_code)}
                    </button>
                </Show>
            </div>
        </form>
    }
}

/// The email address or the phone number, with an icon that follows what is
/// typed: an at sign, or a phone once it starts like a number.
#[component]
fn IdentifierField(input: NodeRef<Input>, sign_in: SignIn) -> impl IntoView {
    let i18n = use_i18n();
    let icon = move || {
        let typed = sign_in.identifier.get();
        let phone = typed
            .trim_start()
            .starts_with(|c: char| c == '+' || c.is_ascii_digit());
        if phone { LuSmartphone } else { LuAtSign }
    };

    view! {
        <label for="identifier">{move || t_string!(i18n, sign_in.identifier_label)}</label>
        <span class="field">
            <span class="field-icon" aria-hidden="true">
                <Icon icon=Signal::derive(icon) />
            </span>
            <input
                id="identifier"
                name="username"
                node_ref=input
                required
                autocomplete="username webauthn"
                autocapitalize="none"
                spellcheck="false"
                aria-describedby="identifier-hint"
                on:input=move |event| {
                    sign_in.identifier.set(event_target_value(&event));
                    sign_in.code_sent.set(false);
                    sign_in.failure.set(None);
                }
            />
        </span>
        <small id="identifier-hint">{move || t_string!(i18n, sign_in.identifier_hint)}</small>
    }
}

/// The password, with a button that shows it while it is typed.
#[component]
fn PasswordField(input: NodeRef<Input>) -> impl IntoView {
    let i18n = use_i18n();
    let shown = RwSignal::new(false);
    let toggle_label = move || {
        if shown.get() {
            t_string!(i18n, sign_in.hide_password)
        } else {
            t_string!(i18n, sign_in.show_password)
        }
    };

    view! {
        <label for="password">{move || t_string!(i18n, sign_in.password_label)}</label>
        <span class="field">
            <span class="field-icon" aria-hidden="true">
                <Icon icon=LuKeyRound />
            </span>
            <input
                id="password"
                name="password"
                type=move || if shown.get() { "text" } else { "password" }
                node_ref=input
                required
                autocomplete="current-password"
            />
            <button
                class="field-toggle"
                type="button"
                aria-label=toggle_label
                aria-pressed=move || shown.get().to_string()
                on:click=move |_| shown.update(|shown| *shown = !*shown)
            >
                <Icon icon=Signal::derive(move || if shown.get() { LuEyeOff } else { LuEye }) />
            </button>
        </span>
    }
}

/// Where the code received goes, once it was sent, over a graduated rule
/// that fills as the six digits are typed.
#[component]
fn CodeField(input: NodeRef<Input>) -> impl IntoView {
    let i18n = use_i18n();
    let typed = RwSignal::new(0_usize);

    view! {
        <p class="done" role="status">{move || t_string!(i18n, sign_in.code_sent)}</p>
        <label for="one-time-code">{move || t_string!(i18n, sign_in.code_label)}</label>
        <span class="code-field">
            <input
                id="one-time-code"
                name="code"
                node_ref=input
                required
                inputmode="numeric"
                autocomplete="one-time-code"
                maxlength="7"
                placeholder="000000"
                on:input=move |event| {
                    typed.set(event_target_value(&event).chars().filter(char::is_ascii_digit).count());
                }
            />
            <span class="code-rule" aria-hidden="true">
                {(0..6)
                    .map(|digit| view! { <i class:filled=move || digit < typed.get()></i> })
                    .collect_view()}
            </span>
        </span>
    }
}

/// The three ways to prove who one is. The marble marks the one chosen, as
/// it marks the current language.
#[component]
fn MethodPicker(sign_in: SignIn) -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <fieldset class="methods">
            <legend class="sr-only">{move || t_string!(i18n, sign_in.method_legend)}</legend>
            {Method::ALL
                .into_iter()
                .map(|choice| {
                    let id = format!("method-{}", choice.code());
                    let target = id.clone();
                    view! {
                        <input
                            type="radio"
                            id=id
                            name="method"
                            value=choice.code()
                            prop:checked=move || sign_in.method.get() == choice
                            on:change=move |_| {
                                sign_in.method.set(choice);
                                sign_in.failure.set(None);
                            }
                        />
                        <label for=target>
                            <span class="method-icon" aria-hidden="true">
                                <Icon icon=choice.icon() />
                            </span>
                            {move || choice.label(i18n.get_locale())}
                        </label>
                    }
                })
                .collect_view()}
        </fieldset>
    }
}

/// A printed recovery code, for the owner who lost their devices.
#[component]
fn RecoveryCodeForm(sign_in: SignIn) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let recovery = NodeRef::<Input>::new();
    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let typed = value(recovery);
        sign_in.start();
        spawn_local(async move {
            sign_in.finish(
                flatten(sign_in_with_recovery_code(typed).await),
                i18n.get_locale_untracked(),
            );
        });
    };

    view! {
        <details class="recovery">
            <summary>
                <span class="method-icon" aria-hidden="true">
                    <Icon icon=LuLifeBuoy />
                </span>
                {move || t_string!(i18n, sign_in.recovery_summary)}
            </summary>
            <form on:submit=submit>
                <label for="recovery-code">{move || t_string!(i18n, sign_in.recovery_label)}</label>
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
                    disabled=move || sign_in.pending.get() || !hydrated.get()
                >
                    {move || t_string!(i18n, sign_in.recovery_button)}
                </button>
            </form>
        </details>
    }
}
