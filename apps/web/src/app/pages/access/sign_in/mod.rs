//! Signing in: a sheet with the form, beside tracing paper where the
//! sign-in is drawn as a sequence diagram while it happens.

mod code;
mod credentials;
mod identifier;
mod link_request;
mod method;
mod methods;
mod password;
mod recovery;
mod state;

use leptos::prelude::*;
use leptos_router::components::Redirect;
use leptos_router::hooks::use_query_map;

use super::TornEdge;
use super::sequence::{Script, Sequence};
use crate::app::layout::Desk;
use crate::app::pages::EntryPanel;
use crate::app::pages::join::Elsewhere;
use crate::app::routes::Page;
use crate::features::account::{
    AccessFailure, DeskAccess, fetch_social_accounts, signed_in_already,
};
use crate::features::invitations::pending_entry;
use crate::features::profile::use_owner;
use crate::i18n::{t_string, td_string, use_i18n};
use credentials::CredentialsForm;
use link_request::{Entry, LinkRequestForm};
pub(super) use method::Method;
use recovery::RecoveryCodeForm;
use state::SignIn;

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
    let entry_param = query.get_untracked().get("entry");
    // A recruiter's sign-in link was opened: one click uses it.
    let ready = entry_param.as_deref() == Some("ready");
    let entry = entry_param.as_deref().and_then(Entry::parse);
    let pending = Resource::new(
        move || (),
        move |()| async move {
            if ready {
                pending_entry().await.ok().flatten()
            } else {
                None
            }
        },
    );
    let elsewhere = Resource::new(|| (), |()| fetch_social_accounts());
    let owner = use_owner();
    let script = Signal::derive(move || Script::SignIn(sign_in.method.get()));
    let trace = Signal::derive(move || sign_in.trace());
    let session = Resource::new(
        || (),
        move |()| signed_in_already(i18n.get_locale_untracked()),
    );

    view! {
        <Desk
            title=|locale, name| td_string!(locale, sign_in.title, name = name).to_string()
            sheet=|locale| td_string!(locale, sign_in.sheet)
        >
            <Suspense>
                {move || Suspend::new(async move {
                    // The server already redirected a page it rendered.
                    if let Ok(access @ (DeskAccess::Owner | DeskAccess::Elsewhere)) = session.await {
                        let own = access.page().path(i18n.get_locale_untracked());
                        return view! { <Redirect path=own /> }.into_any();
                    }

                    if let Some(found) = pending.await {
                        let owner = owner
                            .await
                            .ok()
                            .flatten()
                            .map(|owner| owner.full_name())
                            .unwrap_or_default();
                        return view! { <EntryPanel entry=Some(found) owner /> }.into_any();
                    }

                    let accounts = elsewhere.await.unwrap_or_default();
                    view! {
            <section class="access">
                <div class="access-sheet">
                    <h1>{move || t_string!(i18n, sign_in.heading)}</h1>
                    <p class="access-lede">{move || t_string!(i18n, sign_in.body)}</p>
                    <CredentialsForm sign_in />
                    <p class="failure" role="alert">
                        {move || sign_in.failure.get().map(|failure| failure.message(i18n.get_locale()))}
                    </p>
                    <Elsewhere accounts />
                    <LinkRequestForm entry />
                    <RecoveryCodeForm sign_in />
                    <p class="hint"><span>
                        {move || t_string!(i18n, join.no_account)}
                        " "
                        <a class="pencil" href=move || Page::Join.path(i18n.get_locale())>
                            {move || t_string!(i18n, join.heading)}
                        </a>
                    </span></p>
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
