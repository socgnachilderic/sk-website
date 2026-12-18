use leptos::html::Input;
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::my_presentations::MyPresentations;
use crate::app::layout::Desk;
use crate::app::routes::Page;
use crate::features::account::{
    AccessFailure, AccountView, PasskeyView, fetch_account, register_passkey, renew_recovery_codes,
    set_password, sign_out,
};
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::browser;
use crate::shared::hydration::use_hydrated;

type AccountResource = Resource<Result<AccountView, ServerFnError>>;

/// The account signed in: its passkeys; for the owner, also the password,
/// the recovery codes and the way to the administration; for a recruiter,
/// the presentations they were invited to. Opened from a sign-in
/// link, it registers the first passkey.
#[component]
pub(crate) fn AccountPage() -> impl IntoView {
    let i18n = use_i18n();
    let account: AccountResource = Resource::new(
        move || i18n.get_locale(),
        |lang| fetch_account(lang.code().to_owned()),
    );
    // Shown once, right after they were printed.
    let new_codes = RwSignal::new(None::<Vec<String>>);

    view! {
        <Desk
            title=|locale, name| td_string!(locale, account.title, name = name).to_string()
            sheet=|locale| td_string!(locale, account.sheet)
        >
            <RecoveryCodes codes=new_codes />
            <Suspense>
                {move || Suspend::new(async move {
                    match account.await {
                        Ok(AccountView::SignedIn { is_owner, has_password, passkeys, unused_codes }) => {
                            view! {
                                <AccountDesk
                                    is_owner
                                    has_password
                                    passkeys
                                    unused_codes
                                    account
                                    new_codes
                                />
                            }
                                .into_any()
                        }
                        Ok(AccountView::Enrolling) => view! { <FirstPasskey account new_codes /> }.into_any(),
                        Ok(AccountView::Visitor) => {
                            // The server already redirected a page it rendered.
                            Effect::new(move |_| browser::go_to(Page::SignIn.path(i18n.get_locale_untracked())));
                            ().into_any()
                        }
                        Err(_) => {
                            view! {
                                <p class="failure" role="alert">
                                    {move || t_string!(i18n, sign_in.errors.unexpected)}
                                </p>
                            }
                                .into_any()
                        }
                    }
                })}
            </Suspense>
        </Desk>
    }
}

/// Registers the first passkey, through the sign-in link.
#[component]
fn FirstPasskey(
    account: AccountResource,
    new_codes: RwSignal<Option<Vec<String>>>,
) -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <section class="panel">
            <h1>{move || t_string!(i18n, account.enrol_heading)}</h1>
            <p>{move || t_string!(i18n, account.enrol_body)}</p>
            <PasskeyForm
                label=|locale| td_string!(locale, account.create_passkey)
                done=move |codes| {
                    new_codes.set(codes);
                    account.refetch();
                }
            />
        </section>
    }
}

/// A device name and the button that registers a passkey under it.
#[component]
fn PasskeyForm(
    label: fn(Locale) -> &'static str,
    done: impl Fn(Option<Vec<String>>) + Copy + Send + Sync + 'static,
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

    view! {
        <form class="passkey-form" on:submit=submit>
            <label for="device-name">{move || t_string!(i18n, account.device_label)}</label>
            <input
                id="device-name"
                name="device"
                node_ref=name
                required
                maxlength="60"
                value=move || t_string!(i18n, account.device_default)
            />
            <button class="btn" type="submit" disabled=move || pending.get() || !hydrated.get()>
                {move || if pending.get() { t_string!(i18n, sign_in.waiting) } else { label(i18n.get_locale()) }}
            </button>
            <p class="failure" role="alert">
                {move || failure.get().map(|failure| failure.message(i18n.get_locale()))}
            </p>
        </form>
    }
}

#[component]
fn AccountDesk(
    is_owner: bool,
    has_password: bool,
    passkeys: Vec<PasskeyView>,
    unused_codes: usize,
    account: AccountResource,
    new_codes: RwSignal<Option<Vec<String>>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let added = RwSignal::new(false);
    let failure = RwSignal::new(None::<AccessFailure>);
    let renew = move |_| {
        failure.set(None);
        spawn_local(async move {
            match renew_recovery_codes()
                .await
                .unwrap_or(Err(AccessFailure::Unexpected))
            {
                Ok(codes) => {
                    new_codes.set(Some(codes));
                    account.refetch();
                }
                Err(error) => failure.set(Some(error)),
            }
        });
    };
    let leave = move |_| {
        spawn_local(async move {
            _ = sign_out().await;
            browser::go_to(Page::SignIn.path(i18n.get_locale_untracked()));
        });
    };

    view! {
        <section class="panel">
            <h1>{move || t_string!(i18n, account.heading)}</h1>
            {is_owner
                .then(|| {
                    view! {
                        <div class="admin-links">
                            <a class="btn" href=move || Page::AdminAvailability.path(i18n.get_locale())>
                                {move || t_string!(i18n, account.admin_link)}
                            </a>
                            <a class="btn btn-ghost" href=move || Page::AdminPresentations.path(i18n.get_locale())>
                                {move || t_string!(i18n, account.presentations_link)}
                            </a>
                        </div>
                    }
                })}
        </section>
        // Recruiters come back by link or passkey, never by password.
        {if is_owner {
            view! { <PasswordForm has_password /> }.into_any()
        } else {
            view! { <MyPresentations /> }.into_any()
        }}
        <section class="panel">
            <h2>{move || t_string!(i18n, account.passkeys_heading)}</h2>
            <ul class="passkeys">
                {passkeys
                    .into_iter()
                    .map(|passkey| {
                        let PasskeyView { name, created, last_used } = passkey;
                        view! {
                            <li>
                                <b>{name}</b>
                                <span>
                                    {move || t_string!(i18n, account.passkey_created, date = &created.written(i18n.get_locale())).to_string()}
                                </span>
                                <span>
                                    {move || match last_used {
                                        Some(day) => t_string!(i18n, account.passkey_used, date = &day.written(i18n.get_locale())).to_string(),
                                        None => t_string!(i18n, account.passkey_never_used).to_owned(),
                                    }}
                                </span>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
            <PasskeyForm
                label=|locale| td_string!(locale, account.add_passkey)
                done=move |_| {
                    added.set(true);
                    account.refetch();
                }
            />
            <p class="done" role="status">{move || added.get().then(|| t_string!(i18n, account.passkey_added))}</p>
        </section>
        {is_owner
            .then(|| {
                view! {
                    <section class="panel">
                        <h2>{move || t_string!(i18n, account.codes_heading)}</h2>
                        <p>
                            {move || {
                                t_string!(i18n, account.codes_left, count = &unused_codes.to_string()).to_string()
                            }}
                        </p>
                        <p class="hint">{move || t_string!(i18n, account.codes_warning)}</p>
                        <button class="btn btn-ghost" type="button" on:click=renew>
                            {move || t_string!(i18n, account.renew_codes)}
                        </button>
                        <p class="failure" role="alert">
                            {move || failure.get().map(|failure| failure.message(i18n.get_locale()))}
                        </p>
                    </section>
                }
            })}
        <button class="sign-out" type="button" on:click=leave>
            {move || t_string!(i18n, account.sign_out)}
        </button>
    }
}

/// Sets or replaces the account's password.
#[component]
fn PasswordForm(has_password: bool) -> impl IntoView {
    let i18n = use_i18n();
    let has_password = RwSignal::new(has_password);
    let password = NodeRef::<Input>::new();
    let pending = RwSignal::new(false);
    let hydrated = use_hydrated();
    let outcome = RwSignal::new(None::<Result<(), AccessFailure>>);
    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let Some(input) = password.get_untracked() else {
            return;
        };
        let typed = input.value();
        pending.set(true);
        outcome.set(None);
        spawn_local(async move {
            let result = set_password(typed)
                .await
                .unwrap_or(Err(AccessFailure::Unexpected));
            pending.set(false);
            if result.is_ok() {
                input.set_value("");
                has_password.set(true);
            }
            outcome.set(Some(result));
        });
    };

    view! {
        <section class="panel">
            <h2>{move || t_string!(i18n, account.password_heading)}</h2>
            <p>
                {move || {
                    if has_password.get() { t_string!(i18n, account.password_set) } else { t_string!(i18n, account.password_none) }
                }}
            </p>
            <form class="password-form" on:submit=submit>
                <label for="new-password">{move || t_string!(i18n, account.password_label)}</label>
                <input
                    id="new-password"
                    name="new-password"
                    type="password"
                    node_ref=password
                    required
                    minlength="12"
                    maxlength="128"
                    autocomplete="new-password"
                    aria-describedby="new-password-hint"
                />
                <small id="new-password-hint">{move || t_string!(i18n, account.password_hint)}</small>
                <button class="btn" type="submit" disabled=move || pending.get() || !hydrated.get()>
                    {move || t_string!(i18n, account.password_button)}
                </button>
            </form>
            <p class="done" role="status">
                {move || matches!(outcome.get(), Some(Ok(()))).then(|| t_string!(i18n, account.password_saved))}
            </p>
            <p class="failure" role="alert">
                {move || match outcome.get() {
                    Some(Err(failure)) => Some(failure.message(i18n.get_locale())),
                    _ => None,
                }}
            </p>
        </section>
    }
}

/// Recovery codes just printed: shown once, with a button to print them.
#[component]
fn RecoveryCodes(codes: RwSignal<Option<Vec<String>>>) -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <Show when=move || codes.with(Option::is_some)>
            <section class="panel codes" aria-live="polite">
                <h2>{move || t_string!(i18n, account.new_codes_heading)}</h2>
                <p>{move || t_string!(i18n, account.new_codes_body)}</p>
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
                <button class="btn" type="button" on:click=move |_| browser::print()>
                    {move || t_string!(i18n, account.print)}
                </button>
            </section>
        </Show>
    }
}
