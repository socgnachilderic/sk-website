#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

//! The owner's side: inviting recruiters to a presentation, and following
//! their access. Every use case checks the owner's grant itself; a refusal
//! answers `403 Forbidden`.

use leptos::prelude::*;

use super::InvitationView;
use crate::features::listing::{ListQuery, Listing};
use crate::i18n::Locale;

/// Maps a refused or failed identity use case to the browser's answer.
#[cfg(feature = "ssr")]
pub(super) fn failure(error: identity_application::IdentityError, doing: &str) -> ServerFnError {
    use identity_application::IdentityError;

    use crate::server::session;

    match error {
        IdentityError::AccessDenied(_) => {
            session::forbid();
            ServerFnError::new("only the owner invites recruiters")
        }
        IdentityError::Validation(error) => ServerFnError::new(error.to_string()),
        IdentityError::OwnerInvited => ServerFnError::new("owner"),
        IdentityError::Delivery(error) => {
            tracing::error!(?error, "cannot {doing}: the email did not leave");
            ServerFnError::new("delivery")
        }
        error => {
            tracing::error!(?error, "cannot {doing}");
            ServerFnError::new(format!("cannot {doing}"))
        }
    }
}

/// A day sent by a form (`YYYY-MM-DD`), as the end of that day in UTC.
#[cfg(feature = "ssr")]
fn end_of(day: &str) -> Result<chrono::DateTime<chrono::Utc>, ServerFnError> {
    chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d")
        .ok()
        .and_then(|day| day.and_hms_opt(23, 59, 59))
        .map(|moment| moment.and_utc())
        .ok_or_else(|| ServerFnError::new("a day is expected: YYYY-MM-DD"))
}

/// Every invitation, the latest first, or only those to what was sent
/// from `presentation`.
#[server]
pub(crate) async fn fetch_invitations(
    language: Locale,
    presentation: Option<String>,
) -> Result<Vec<InvitationView>, ServerFnError> {
    use crate::server::applications::applications;
    use crate::server::session::owner_or_sign_in;

    let actor = owner_or_sign_in(language).await?;
    let (_, sent, invitations) = applications(actor).await.map_err(|error| {
        tracing::error!(?error, "cannot list the invitations");
        ServerFnError::new("cannot list the invitations")
    })?;
    let lines = InvitationView::lines(&sent, invitations, chrono::Utc::now());
    Ok(match presentation {
        Some(presentation) => lines
            .into_iter()
            .filter(|line| line.presentation.as_ref() == Some(&presentation))
            .collect(),
        None => lines,
    })
}

/// A page of the invitations, or of those to what was sent from
/// `presentation`, filtered by recruiter and state and sorted as `query`
/// asks.
// JSON carries the query as one value.
#[server(input = leptos::server_fn::codec::Json)]
pub(crate) async fn list_invitations(
    language: Locale,
    presentation: Option<String>,
    query: ListQuery,
) -> Result<Listing<InvitationView>, ServerFnError> {
    use sk_kernel::PageRequest;

    use super::listing::RULES;

    let lines = fetch_invitations(language, presentation).await?;
    Ok(query.serve(lines, &RULES, PageRequest::DEFAULT_SIZE))
}

/// Freezes the presentation as it stands and invites a recruiter to read
/// it, until the end of `until` (sixty days when not given).
#[server]
pub(crate) async fn invite_recruiter(
    presentation: String,
    first_name: String,
    last_name: String,
    email: String,
    company: Option<String>,
    until: Option<String>,
) -> Result<(), ServerFnError> {
    use identity_application::directory::FileRecruiter;
    use identity_application::invitations::InviteRecruiter;
    use resume_application::ResumeError;
    use resume_application::sent::FreezePresentation;
    use sk_kernel::CommandHandler;

    use crate::server::session::{self, actor, app_state};

    let actor = actor().await?;
    let state = app_state()?;
    let access_until = until
        .as_deref()
        .filter(|day| !day.is_empty())
        .map(end_of)
        .transpose()?;
    let sent = state
        .freeze_presentation
        .handle(FreezePresentation {
            actor: actor.clone(),
            presentation,
        })
        .await
        .map_err(|error| match error {
            ResumeError::AccessDenied(_) => {
                session::forbid();
                ServerFnError::new("only the owner sends presentations")
            }
            ResumeError::Repository(error) => {
                tracing::error!(?error, "cannot send the presentation");
                ServerFnError::new("cannot send the presentation")
            }
            refused => ServerFnError::new(refused.to_string()),
        })?;
    let resource = sent
        .id
        .parse()
        .map_err(|_| ServerFnError::new("cannot send the presentation"))?;
    let invited = state
        .invite
        .handle(InviteRecruiter {
            actor,
            first_name,
            last_name,
            email,
            company,
            language: sent.language,
            resource,
            label: sent.title,
            access_until,
        })
        .await
        .map_err(|error| failure(error, "invite the recruiter"))?;
    tracing::info!("recruiter invited");
    // The suggestions follow the invitation; missing it only costs a
    // suggestion until `sk-cli reindex`.
    let filed = state
        .file_recruiter
        .handle(FileRecruiter {
            account: invited.account,
            company: invited.company,
        })
        .await;
    if let Err(error) = filed {
        tracing::warn!(?error, "cannot file the recruiter for suggestions");
    }
    Ok(())
}

/// Cuts an access off, at once.
#[server]
pub(crate) async fn revoke_invitation(id: String) -> Result<(), ServerFnError> {
    use identity_application::invitations::RevokeInvitation;
    use sk_kernel::CommandHandler;

    use crate::server::session::{actor, app_state};

    app_state()?
        .invite
        .handle(RevokeInvitation {
            actor: actor().await?,
            id,
        })
        .await
        .map_err(|error| failure(error, "revoke the invitation"))
}

/// Gives an access until the end of `until`, even after it was cut off.
#[server]
pub(crate) async fn extend_invitation(id: String, until: String) -> Result<(), ServerFnError> {
    use identity_application::invitations::ExtendInvitation;
    use sk_kernel::CommandHandler;

    use crate::server::session::{actor, app_state};

    app_state()?
        .invite
        .handle(ExtendInvitation {
            actor: actor().await?,
            id,
            until: end_of(&until)?,
        })
        .await
        .map_err(|error| failure(error, "extend the invitation"))
}

/// Sends an invitation again, with a new link.
#[server]
pub(crate) async fn resend_invitation(id: String) -> Result<(), ServerFnError> {
    use identity_application::invitations::ResendInvitation;
    use sk_kernel::CommandHandler;

    use crate::server::session::{actor, app_state};

    app_state()?
        .invite
        .handle(ResendInvitation {
            actor: actor().await?,
            id,
        })
        .await
        .map_err(|error| failure(error, "send the invitation again"))
}
