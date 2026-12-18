#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

//! The recruiter's side: a link opened in this browser, used by a click
//! (a mail scanner following the link must not spend it), a sign-in link
//! asked for by email, and what they were invited to.

use leptos::prelude::*;

use super::{EntryView, MyInvitationView};

/// The link opened in this browser and not used yet, if it still works.
#[server]
pub(crate) async fn pending_entry() -> Result<Option<EntryView>, ServerFnError> {
    super::sent::pending().await
}

/// Uses the link opened in this browser: signs its account in, and answers
/// where to go next.
#[server]
pub(crate) async fn use_entry() -> Result<String, ServerFnError> {
    use identity_application::invitations::OpenLink;
    use sk_kernel::{CommandHandler, Language};

    use crate::app::routes::{Detail, Page};
    use crate::i18n::Locale;
    use crate::server::session::{self, app_state};

    let state = app_state()?;
    let Some(link) = session::cookie(session::ENTRY).await? else {
        return Err(ServerFnError::new("no link was opened"));
    };
    let opened = state
        .invite
        .handle(OpenLink { link })
        .await
        .map_err(|error| {
            tracing::warn!(?error, "sign-in link refused");
            ServerFnError::new("the link no longer works")
        })?;
    session::open(&opened.session)?;
    session::send(&session::clear(session::ENTRY, state.site().is_secure()));
    tracing::info!("signed in by link");
    let lang = match opened.language {
        Language::French => Locale::fr,
        Language::English => Locale::en,
    };
    Ok(match opened.target {
        Some(target) => Detail::Presentation.path(lang, &target.to_string()),
        None => Page::Account.path(lang).to_owned(),
    })
}

/// Emails a sign-in link to a recruiter. The answer never tells whether
/// the address is known.
#[server]
pub(crate) async fn send_sign_in_link(email: String) -> Result<(), ServerFnError> {
    use identity_application::IdentityError;
    use identity_application::invitations::SendSignInLink;
    use sk_kernel::CommandHandler;

    use crate::server::session::app_state;

    match app_state()?.invite.handle(SendSignInLink { email }).await {
        Ok(()) => Ok(()),
        Err(IdentityError::Validation(_)) => Err(ServerFnError::new("invalid email")),
        Err(error) => {
            tracing::error!(?error, "cannot send a sign-in link");
            Err(ServerFnError::new("delivery"))
        }
    }
}

/// What the account signed in was invited to, the latest first.
#[server]
pub(crate) async fn fetch_my_invitations() -> Result<Vec<MyInvitationView>, ServerFnError> {
    use identity_application::invitations::MyInvitations;
    use sk_kernel::QueryHandler;

    use crate::server::session::{actor, app_state};
    use crate::shared::i18n::Date;

    let actor = actor().await?;
    if actor.signed_in().is_err() {
        return Ok(Vec::new());
    }
    let invitations = app_state()?
        .invitations
        .handle(MyInvitations { actor })
        .await
        .map_err(|error| super::api::failure(error, "list the invitations"))?;
    Ok(invitations
        .into_iter()
        .map(|invitation| MyInvitationView {
            sent: invitation.resource.to_string(),
            label: invitation.label,
            expires: Date::from(invitation.expires_at),
            live: matches!(invitation.state, "sent" | "opened"),
        })
        .collect())
}
