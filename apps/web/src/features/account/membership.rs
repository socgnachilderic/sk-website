#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

//! Becoming a member, then keeping one's own account: name, language,
//! passkeys, a copy of one's data, leaving.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::i18n::Locale;
use crate::shared::error::AppError;

/// Where everyone takes a copy of what the site keeps about them.
pub(crate) const MY_DATA_PATH: &str = "/auth/my-data";

/// An account people may already have elsewhere, such as Google's: those the
/// identity provider offers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SocialAccount {
    pub(crate) name: String,
    /// The name people know it by, the same in every language.
    pub(crate) label: String,
}

impl SocialAccount {
    /// Where to go to sign in with it.
    pub(crate) fn path(&self) -> String {
        format!("/auth/with/{}", self.name)
    }

    #[cfg(feature = "ssr")]
    async fn offered(state: &crate::server::AppState) -> Vec<Self> {
        use identity_application::ports::SocialProviders;

        state
            .provider
            .offered()
            .await
            .into_iter()
            .map(|provider| Self {
                name: provider.name,
                label: provider.label,
            })
            .collect()
    }
}

/// Where a visitor of the joining page stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum JoiningView {
    /// They have an account.
    SignedIn,
    /// Their address is theirs: only their name is missing.
    AlmostThere {
        email: String,
        first_name: String,
        last_name: String,
    },
    Visitor(Vec<SocialAccount>),
}

/// How someone is known on the site.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ProfileView {
    pub(crate) first_name: String,
    pub(crate) last_name: String,
    /// Blank when they appear under their own name.
    pub(crate) display_name: String,
    pub(crate) email: String,
    pub(crate) language: Locale,
}

#[cfg(feature = "ssr")]
fn failure(error: identity_application::IdentityError, doing: &str) -> AppError {
    use identity_application::IdentityError;
    use identity_domain::ValidationError;

    use crate::shared::error::Refusal;

    match error {
        IdentityError::AccessDenied(_) | IdentityError::NoSession | IdentityError::NotForOwner => {
            AppError::forbidden()
        }
        IdentityError::UnknownLink | IdentityError::Link(_) | IdentityError::NoPasskey => {
            AppError::not_found()
        }
        IdentityError::Validation(ValidationError::InvalidEmail { .. }) => {
            AppError::refused(Refusal::InvalidEmail)
        }
        IdentityError::Validation(_) | IdentityError::NotConfirmed => {
            AppError::refused(Refusal::Unreadable)
        }
        IdentityError::Delivery(error) => AppError::undelivered(&error, doing),
        error => AppError::failed(&error, doing),
    }
}

/// The accounts elsewhere one may sign in with.
#[server]
pub(crate) async fn fetch_social_accounts() -> Result<Vec<SocialAccount>, AppError> {
    Ok(SocialAccount::offered(&crate::server::session::app_state()?).await)
}

#[server]
pub(crate) async fn fetch_joining() -> Result<JoiningView, AppError> {
    use identity_application::members::PreviewSignUp;
    use sk_kernel::QueryHandler;

    use crate::server::session::{ENTRY, actor, app_state, cookie};

    let state = app_state()?;

    if actor().await?.signed_in().is_ok() {
        return Ok(JoiningView::SignedIn);
    }

    if let Some(link) = cookie(ENTRY).await?
        && let Ok(sign_up) = state.membership.handle(PreviewSignUp { link }).await
    {
        return Ok(JoiningView::AlmostThere {
            email: sign_up.email,
            first_name: sign_up.first_name.unwrap_or_default(),
            last_name: sign_up.last_name.unwrap_or_default(),
        });
    }

    Ok(JoiningView::Visitor(SocialAccount::offered(&state).await))
}

/// Emails the link that ends a sign-up. The answer never tells whether the
/// address already has an account.
#[server]
pub(crate) async fn ask_to_join(email: String, language: Locale) -> Result<(), AppError> {
    use identity_application::members::AskToJoin;
    use sk_kernel::CommandHandler;

    use crate::server::session::{app_state, origin};
    use crate::shared::error::Refusal;

    let state = app_state()?;

    if !state.join_guard.admits(origin().await).await {
        return Err(AppError::refused(Refusal::TooOften));
    }

    state
        .membership
        .handle(AskToJoin {
            email,
            language: language.into(),
        })
        .await
        .map_err(|error| failure(error, "send a sign-up link"))
}

/// Creates the account of the sign-up opened in this browser, and signs it
/// in.
#[server]
pub(crate) async fn join(
    first_name: String,
    last_name: String,
    language: Locale,
) -> Result<(), AppError> {
    use identity_application::members::Join;
    use sk_kernel::CommandHandler;

    use crate::server::session::{self, app_state};

    let state = app_state()?;

    let Some(link) = session::cookie(session::ENTRY).await? else {
        return Err(AppError::not_found());
    };

    let session = state
        .membership
        .handle(Join {
            link,
            first_name,
            last_name,
            language: language.into(),
        })
        .await
        .map_err(|error| failure(error, "create a member's account"))?;
    session::open(&session)?;
    session::send(&session::clear(session::ENTRY, state.site().is_secure()));
    tracing::info!("a member joined");
    Ok(())
}

#[server]
pub(crate) async fn fetch_profile() -> Result<ProfileView, AppError> {
    use identity_application::members::GetMyProfile;
    use sk_kernel::QueryHandler;

    use crate::server::session::{actor, app_state};

    let actor = actor().await?;
    app_state()?
        .account
        .handle(GetMyProfile { actor })
        .await
        .map(|profile| ProfileView {
            first_name: profile.first_name,
            last_name: profile.last_name,
            display_name: profile.display_name.unwrap_or_default(),
            email: profile.email,
            language: profile.language.into(),
        })
        .map_err(|error| failure(error, "read an account"))
}

#[server]
pub(crate) async fn save_profile(
    first_name: String,
    last_name: String,
    display_name: String,
    language: Locale,
) -> Result<(), AppError> {
    use identity_application::members::UpdateProfile;
    use sk_kernel::{CommandHandler, ContentTopic};

    use crate::server::session::{actor, app_state};

    let state = app_state()?;
    state
        .account
        .handle(UpdateProfile {
            actor: actor().await?,
            first_name,
            last_name,
            display_name,
            language: language.into(),
        })
        .await
        .map_err(|error| failure(error, "change an account"))?;
    // The owner's name is on every page.
    state.cache.forget(ContentTopic::Identity);
    Ok(())
}

#[server]
pub(crate) async fn remove_passkey(id: String) -> Result<(), AppError> {
    use identity_application::members::RemovePasskey;
    use sk_kernel::CommandHandler;

    use crate::server::session::{actor, app_state};

    let Ok(passkey) = id.parse() else {
        return Err(AppError::not_found());
    };

    app_state()?
        .account
        .handle(RemovePasskey {
            actor: actor().await?,
            passkey,
        })
        .await
        .map_err(|error| failure(error, "remove a passkey"))
}

/// Deletes the account signed in, once its address was typed.
#[server]
pub(crate) async fn delete_account(email: String) -> Result<(), AppError> {
    use identity_application::members::DeleteAccount;
    use sk_kernel::CommandHandler;

    use crate::server::session::{self, actor, app_state};

    let state = app_state()?;
    state
        .account
        .handle(DeleteAccount {
            actor: actor().await?,
            email,
        })
        .await
        .map_err(|error| failure(error, "delete an account"))?;
    // Their testimonial left with them.
    state.cache.forget(sk_kernel::ContentTopic::Site);
    session::send(&session::clear(session::SESSION, state.site().is_secure()));
    tracing::info!("an account was deleted");
    Ok(())
}
