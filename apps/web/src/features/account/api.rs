#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

//! Server functions of the account. A failure the visitor can act on (a used
//! link, a wrong code) is a value, [`AccessFailure`]; `ServerFnError` is kept
//! for what they cannot.

use leptos::prelude::*;

use super::model::{AccessFailure, AccountView, ChallengeView};

/// What the account page shows. Sends a visitor without a session or a
/// sign-in link to the sign-in page.
#[server]
pub(crate) async fn fetch_account(language: String) -> Result<AccountView, ServerFnError> {
    use identity_application::queries::{CheckLoginLink, GetAccessOverview};
    use sk_kernel::{Grant, QueryHandler};

    use super::PasskeyView;
    use crate::app::routes::Page;
    use crate::server::session::{self, app_state};
    use crate::shared::i18n::Lang;

    let state = app_state()?;
    let actor = session::actor().await?;
    if actor.holds(Grant::Owner) {
        let overview = state
            .access_overview
            .handle(GetAccessOverview { actor })
            .await
            .map_err(|error| {
                tracing::error!(?error, "cannot read the owner's access");
                ServerFnError::new("cannot read the account")
            })?;
        return Ok(AccountView::Owner {
            passkeys: overview
                .passkeys
                .into_iter()
                .map(PasskeyView::from)
                .collect(),
            unused_codes: overview.unused_recovery_codes,
        });
    }
    if let Some(link) = session::cookie(session::LINK).await?
        && state.access.handle(CheckLoginLink { link }).await.is_ok()
    {
        return Ok(AccountView::Enrolling);
    }
    let lang = Lang::from_code(&language).unwrap_or(Lang::FALLBACK);
    leptos_axum::redirect(Page::SignIn.path(lang));
    Ok(AccountView::Visitor)
}

/// Starts registering a passkey, for the session's account, else for the
/// sign-in link's.
#[server]
pub(crate) async fn start_enrolment() -> Result<Result<ChallengeView, AccessFailure>, ServerFnError>
{
    use identity_application::commands::StartPasskeyEnrolment;
    use sk_kernel::CommandHandler;

    use crate::server::session::app_state;

    let Some(access) = enrolment_access().await? else {
        return Ok(Err(AccessFailure::SessionEnded));
    };
    Ok(app_state()?
        .enrolment
        .handle(StartPasskeyEnrolment { access })
        .await
        .map(ChallengeView::from)
        .map_err(AccessFailure::from))
}

/// Finishes registering a passkey. Through a sign-in link, it also signs in;
/// returns the recovery codes when new ones were printed.
#[server]
pub(crate) async fn finish_enrolment(
    ceremony: String,
    response: String,
    name: String,
) -> Result<Result<Option<Vec<String>>, AccessFailure>, ServerFnError> {
    use identity_application::commands::FinishPasskeyEnrolment;
    use sk_kernel::CommandHandler;

    use crate::server::session::{self, app_state};

    let state = app_state()?;
    let Some(access) = enrolment_access().await? else {
        return Ok(Err(AccessFailure::SessionEnded));
    };
    let Ok(ceremony) = ceremony.parse() else {
        return Ok(Err(AccessFailure::PasskeyFailed));
    };
    let enrolment = match state
        .enrolment
        .handle(FinishPasskeyEnrolment {
            access,
            ceremony,
            response,
            name,
        })
        .await
    {
        Ok(enrolment) => enrolment,
        Err(error) => return Ok(Err(error.into())),
    };
    let secure = state.site().is_secure();
    if let Some(issued) = enrolment.session {
        session::send(&session::set(
            session::SESSION,
            &issued.secret,
            issued.expires_at,
            secure,
        ));
        session::send(&session::clear(session::LINK, secure));
    }
    Ok(Ok(enrolment.recovery_codes))
}

/// The session's account if one is signed in, else the sign-in link's.
#[cfg(feature = "ssr")]
async fn enrolment_access()
-> Result<Option<identity_application::commands::EnrolmentAccess>, ServerFnError> {
    use identity_application::commands::EnrolmentAccess;

    use crate::server::session;

    if let Some(secret) = session::cookie(session::SESSION).await?
        && !matches!(session::actor().await?, sk_kernel::Actor::Visitor)
    {
        return Ok(Some(EnrolmentAccess::Session(secret)));
    }
    Ok(session::cookie(session::LINK)
        .await?
        .map(EnrolmentAccess::Link))
}

/// Starts signing the owner in with a passkey.
#[server]
pub(crate) async fn start_sign_in() -> Result<Result<ChallengeView, AccessFailure>, ServerFnError> {
    use identity_application::commands::StartSignIn;
    use sk_kernel::CommandHandler;

    use crate::server::session::app_state;

    Ok(app_state()?
        .sign_in
        .handle(StartSignIn)
        .await
        .map(ChallengeView::from)
        .map_err(AccessFailure::from))
}

/// Finishes signing in with the passkey's signature.
#[server]
pub(crate) async fn finish_sign_in(
    ceremony: String,
    response: String,
) -> Result<Result<(), AccessFailure>, ServerFnError> {
    use identity_application::commands::FinishSignIn;
    use sk_kernel::CommandHandler;

    use crate::server::session::{self, app_state};

    let state = app_state()?;
    let Ok(ceremony) = ceremony.parse() else {
        return Ok(Err(AccessFailure::PasskeyFailed));
    };
    match state
        .sign_in
        .handle(FinishSignIn { ceremony, response })
        .await
    {
        Ok(issued) => {
            let secure = state.site().is_secure();
            session::send(&session::set(
                session::SESSION,
                &issued.secret,
                issued.expires_at,
                secure,
            ));
            Ok(Ok(()))
        }
        Err(error) => Ok(Err(error.into())),
    }
}

/// Signs in with a printed recovery code, which then stops working.
#[server]
pub(crate) async fn sign_in_with_code(
    code: String,
) -> Result<Result<(), AccessFailure>, ServerFnError> {
    use identity_application::commands::SignInWithRecoveryCode;
    use sk_kernel::CommandHandler;

    use crate::server::session::{self, app_state};

    let state = app_state()?;
    match state.sessions.handle(SignInWithRecoveryCode { code }).await {
        Ok(issued) => {
            let secure = state.site().is_secure();
            session::send(&session::set(
                session::SESSION,
                &issued.secret,
                issued.expires_at,
                secure,
            ));
            Ok(Ok(()))
        }
        Err(error) => Ok(Err(error.into())),
    }
}

/// Prints a new set of recovery codes; the previous ones stop working.
#[server]
pub(crate) async fn renew_recovery_codes()
-> Result<Result<Vec<String>, AccessFailure>, ServerFnError> {
    use identity_application::commands::RenewRecoveryCodes;
    use sk_kernel::CommandHandler;

    use crate::server::session::{self, app_state};

    let actor = session::actor().await?;
    let renewed = app_state()?
        .renew_recovery_codes
        .handle(RenewRecoveryCodes { actor })
        .await
        .map_err(AccessFailure::from);
    if renewed == Err(AccessFailure::SessionEnded) {
        session::forbid();
    }
    Ok(renewed)
}

/// Ends the session of this browser.
#[server]
pub(crate) async fn sign_out() -> Result<(), ServerFnError> {
    use identity_application::commands::SignOut;
    use sk_kernel::CommandHandler;

    use crate::server::session::{self, app_state};

    let state = app_state()?;
    if let Some(secret) = session::cookie(session::SESSION).await? {
        state
            .sessions
            .handle(SignOut { session: secret })
            .await
            .map_err(|error| {
                tracing::error!(?error, "cannot end a session");
                ServerFnError::new("cannot sign out")
            })?;
    }
    session::send(&session::clear(session::SESSION, state.site().is_secure()));
    Ok(())
}
