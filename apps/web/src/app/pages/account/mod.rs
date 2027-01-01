mod comments;
mod my_data;
mod my_presentations;
mod news;
mod passkeys;
mod password;
mod profile;
mod recovery;

use leptos::prelude::*;
use leptos::task::spawn_local;

use self::comments::AnswerNewsCard;
use self::my_data::MyDataCard;
use self::my_presentations::MyPresentations;
use self::news::NewsCard;
use self::passkeys::{PasskeyForm, PasskeysCard};
use self::password::PasswordCard;
use self::profile::ProfileCard;
use self::recovery::{RecoveryCard, RecoveryCodes};
use crate::app::layout::{Section, Workshop};
use crate::app::routes::Page;
use crate::features::account::{
    AccountView, PasskeyView, ProfileView, fetch_account, fetch_profile, sign_out,
};
use crate::features::clients::{NewsTopic, fetch_wanted_news};
use crate::features::discussion::wants_answer_news;
use crate::features::invitations::{MyInvitationView, fetch_my_invitations};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::browser;
use crate::shared::components::{Alert, Card, PageHead, Tone};
use crate::shared::error::AppError;

type AccountResource = Resource<Result<AccountView, AppError>>;

/// The account signed in: its name, its passkeys, its data; for the owner, also the password,
/// the recovery codes and the way to the administration; for a recruiter,
/// the presentations they were invited to. Opened from a sign-in
/// link, it registers the first passkey.
#[component]
pub(crate) fn AccountPage() -> impl IntoView {
    let i18n = use_i18n();
    let account: AccountResource = Resource::new(move || i18n.get_locale(), fetch_account);
    // Read here, not by its card: a resource made below the page's `Suspend`
    // loses the request's context when the server draws it again.
    let invitations = Resource::new(|| (), |()| fetch_my_invitations());
    let wanted_news = Resource::new(|| (), |()| fetch_wanted_news());
    let answer_news = Resource::new(|| (), |()| wants_answer_news());
    let profile = Resource::new(|| (), |()| fetch_profile());
    // Shown once, right after they were printed.
    let new_codes = RwSignal::new(None::<Vec<String>>);
    // What was just done, above the cards: they are drawn again once the
    // account is read again.
    let notice = RwSignal::new(None::<String>);

    view! {
        <Workshop
            section=Section::Security
            title=|locale, name| td_string!(locale, account.title, name = name).to_string()
            sheet=|locale| td_string!(locale, account.sheet)
        >
            <RecoveryCodes codes=new_codes />
            <Alert tone=Tone::Success message=notice />
            <Transition>
                {move || Suspend::new(async move {
                    let invitations = invitations.await.unwrap_or_default();
                    let wanted_news = wanted_news.await.ok();
                    let answer_news = answer_news.await.ok();
                    let profile = profile.await.ok();

                    match account.await {
                        Ok(AccountView::SignedIn { is_owner, is_client, has_password, passkeys, unused_codes }) => {
                            view! {
                                <AccountDesk
                                    is_owner
                                    is_client
                                    has_password
                                    passkeys
                                    unused_codes
                                    invitations
                                    wanted_news
                                    answer_news
                                    profile
                                    account
                                    new_codes
                                    notice
                                />
                            }
                                .into_any()
                        }
                        Ok(AccountView::Enrolling) => view! { <FirstPasskey account new_codes /> }.into_any(),
                        Ok(AccountView::Visitor) => {
                            // The server already redirected a page it rendered.
                            Effect::new(move |_| browser::go_to(&Page::SignIn.path(i18n.get_locale_untracked())));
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
            </Transition>
        </Workshop>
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

#[component]
fn AccountDesk(
    is_owner: bool,
    is_client: bool,
    has_password: bool,
    passkeys: Vec<PasskeyView>,
    unused_codes: usize,
    invitations: Vec<MyInvitationView>,
    /// `None` when it could not be read.
    wanted_news: Option<Vec<NewsTopic>>,
    answer_news: Option<bool>,
    profile: Option<ProfileView>,
    account: AccountResource,
    new_codes: RwSignal<Option<Vec<String>>>,
    notice: RwSignal<Option<String>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let email = profile.as_ref().map(|profile| profile.email.clone());
    let leave = move |_| {
        spawn_local(async move {
            _ = sign_out().await;
            browser::go_to(&Page::SignIn.path(i18n.get_locale_untracked()));
        });
    };

    view! {
        <PageHead title=Signal::derive(move || t_string!(i18n, account.heading).to_owned()) />
        <div class="cards">
            {profile.map(|profile| view! { <ProfileCard profile notice /> })}
            // Recruiters come back by link or passkey, never by password.
            {if is_owner {
                view! { <PasswordCard has_password notice /> }.into_any()
            } else {
                view! { <MyPresentations invitations /> }.into_any()
            }}
            {is_client.then(|| view! {
                <Card heading=|locale| td_string!(locale, client_space.heading)>
                    <p class="hint">{move || t_string!(i18n, client_space.from_account)}</p>
                    <a class="btn btn-line" href=move || Page::ClientSpace.path(i18n.get_locale())>
                        {move || t_string!(i18n, client_space.enter)}
                    </a>
                </Card>
            })}
            // The projects are the owner's and the clients'.
            {wanted_news
                .filter(|_| is_owner || is_client)
                .map(|wanted| view! { <NewsCard wanted notice /> })}
            {answer_news.map(|wanted| view! { <AnswerNewsCard wanted notice /> })}
            <PasskeysCard passkeys account notice />
            {is_owner.then(|| view! { <RecoveryCard unused_codes account new_codes /> })}
            {email.map(|email| view! { <MyDataCard email is_owner /> })}
        </div>
        // The owner signs out from the workshop's account menu.
        {(!is_owner)
            .then(|| {
                view! {
                    <button class="sign-out" type="button" on:click=leave>
                        {move || t_string!(i18n, account.sign_out)}
                    </button>
                }
            })}
    }
}
