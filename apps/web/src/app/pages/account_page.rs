use leptos::html::Input;
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::app::layout::Desk;
use crate::app::routes::Page;
use crate::features::account::{
    AccessFailure, AccountView, PasskeyView, fetch_account, register_passkey, renew_recovery_codes,
    sign_out,
};
use crate::shared::browser;
use crate::shared::hydration::use_hydrated;
use crate::shared::i18n::{fill, use_lang, use_messages};

type AccountResource = Resource<Result<AccountView, ServerFnError>>;

/// The owner's account: their passkeys, their recovery codes and the way to
/// the administration. Opened from a sign-in link, it registers the first
/// passkey.
#[component]
pub(crate) fn AccountPage() -> impl IntoView {
    let t = use_messages();
    let lang = use_lang();
    let account: AccountResource = Resource::new(
        move || lang.get(),
        |lang| fetch_account(lang.code().to_owned()),
    );
    // Shown once, right after they were printed.
    let new_codes = RwSignal::new(None::<Vec<String>>);

    view! {
        <Desk title=|t| t.account.title sheet=|t| t.account.sheet>
            <RecoveryCodes codes=new_codes />
            <Suspense>
                {move || Suspend::new(async move {
                    match account.await {
                        Ok(AccountView::Owner { passkeys, unused_codes }) => {
                            view! { <OwnerDesk passkeys unused_codes account new_codes /> }.into_any()
                        }
                        Ok(AccountView::Enrolling) => view! { <FirstPasskey account new_codes /> }.into_any(),
                        Ok(AccountView::Visitor) => {
                            // The server already redirected a page it rendered.
                            Effect::new(move |_| browser::go_to(Page::SignIn.path(lang.get_untracked())));
                            ().into_any()
                        }
                        Err(_) => {
                            view! {
                                <p class="failure" role="alert">
                                    {move || t.get().sign_in.errors.unexpected}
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
    let t = use_messages();

    view! {
        <section class="panel">
            <h1>{move || t.get().account.enrol_heading}</h1>
            <p>{move || t.get().account.enrol_body}</p>
            <PasskeyForm
                label=|t| t.account.create_passkey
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
    label: fn(&crate::shared::i18n::Messages) -> &'static str,
    done: impl Fn(Option<Vec<String>>) + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let t = use_messages();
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
            <label for="device-name">{move || t.get().account.device_label}</label>
            <input
                id="device-name"
                name="device"
                node_ref=name
                required
                maxlength="60"
                value=move || t.get().account.device_default
            />
            <button class="btn" type="submit" disabled=move || pending.get() || !hydrated.get()>
                {move || if pending.get() { t.get().sign_in.waiting } else { label(t.get()) }}
            </button>
            <p class="failure" role="alert">
                {move || failure.get().map(|failure| failure.message(t.get()))}
            </p>
        </form>
    }
}

#[component]
fn OwnerDesk(
    passkeys: Vec<PasskeyView>,
    unused_codes: usize,
    account: AccountResource,
    new_codes: RwSignal<Option<Vec<String>>>,
) -> impl IntoView {
    let t = use_messages();
    let lang = use_lang();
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
            browser::go_to(Page::SignIn.path(lang.get_untracked()));
        });
    };

    view! {
        <section class="panel">
            <h1>{move || t.get().account.heading}</h1>
            <a class="btn" href=move || Page::AdminAvailability.path(lang.get())>
                {move || t.get().account.admin_link}
            </a>
        </section>
        <section class="panel">
            <h2>{move || t.get().account.passkeys_heading}</h2>
            <ul class="passkeys">
                {passkeys
                    .into_iter()
                    .map(|passkey| {
                        let PasskeyView { name, created, last_used } = passkey;
                        view! {
                            <li>
                                <b>{name}</b>
                                <span>
                                    {move || fill(t.get().account.passkey_created, "date", &created.written(t.get()))}
                                </span>
                                <span>
                                    {move || match last_used {
                                        Some(day) => fill(t.get().account.passkey_used, "date", &day.written(t.get())),
                                        None => t.get().account.passkey_never_used.to_owned(),
                                    }}
                                </span>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
            <PasskeyForm
                label=|t| t.account.add_passkey
                done=move |_| {
                    added.set(true);
                    account.refetch();
                }
            />
            <p class="done" role="status">{move || added.get().then(|| t.get().account.passkey_added)}</p>
        </section>
        <section class="panel">
            <h2>{move || t.get().account.codes_heading}</h2>
            <p>{move || fill(t.get().account.codes_left, "count", &unused_codes.to_string())}</p>
            <p class="hint">{move || t.get().account.codes_warning}</p>
            <button class="btn btn-ghost" type="button" on:click=renew>
                {move || t.get().account.renew_codes}
            </button>
            <p class="failure" role="alert">
                {move || failure.get().map(|failure| failure.message(t.get()))}
            </p>
        </section>
        <button class="sign-out" type="button" on:click=leave>
            {move || t.get().account.sign_out}
        </button>
    }
}

/// Recovery codes just printed: shown once, with a button to print them.
#[component]
fn RecoveryCodes(codes: RwSignal<Option<Vec<String>>>) -> impl IntoView {
    let t = use_messages();

    view! {
        <Show when=move || codes.with(Option::is_some)>
            <section class="panel codes" aria-live="polite">
                <h2>{move || t.get().account.new_codes_heading}</h2>
                <p>{move || t.get().account.new_codes_body}</p>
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
                    {move || t.get().account.print}
                </button>
            </section>
        </Show>
    }
}
