//! The identifier, the method, and what the method asks for.

use leptos::html::Input;
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::code::CodeField;
use super::identifier::IdentifierField;
use super::method::Method;
use super::methods::MethodPicker;
use super::password::PasswordField;
use super::state::{SignIn, flatten, value};
use crate::features::account::{
    request_sign_in_code, sign_in_with_one_time_code, sign_in_with_passkey, sign_in_with_password,
};
use crate::i18n::{scope_locale, t_string, td_string, use_i18n};
use crate::shared::components::ArrowIcon;
use crate::shared::hydration::use_hydrated;

/// The identifier, the method, and what the method asks for. One form holds
/// the identifier and the password, so password managers recognise it and
/// offer to fill it.
#[component]
pub(super) fn CredentialsForm(sign_in: SignIn) -> impl IntoView {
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
