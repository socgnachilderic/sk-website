#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

//! A prospect's message, and what the owner does about it. Every use case
//! checks the owner's grant itself.

use leptos::prelude::*;

use super::{AcceptEntry, OrganisationView, RequestView};
use crate::i18n::Locale;
use crate::shared::error::AppError;

/// Maps a refused or failed client use case to the browser's answer.
#[cfg(feature = "ssr")]
pub(super) fn failure(error: client_application::ClientError, doing: &str) -> AppError {
    use client_application::ClientError;
    use client_domain::ValidationError;

    use crate::shared::error::Refusal;

    match error {
        ClientError::Denied(_) => AppError::forbidden(),
        ClientError::UnknownRequest
        | ClientError::UnknownOrganisation
        | ClientError::UnknownProject
        | ClientError::UnknownDocument
        | ClientError::UnknownFeedback
        | ClientError::Invalid(ValidationError::UnknownTask)
        | ClientError::UnknownMember => AppError::not_found(),
        ClientError::TooManyRequests => AppError::refused(Refusal::TooOften),
        ClientError::OwnerInvited => AppError::refused(Refusal::OwnerInvited),
        ClientError::Undelivered(error) => AppError::undelivered(&error, doing),
        ClientError::Invalid(ValidationError::InvalidEmail) => {
            AppError::refused(Refusal::InvalidEmail)
        }
        ClientError::Invalid(ValidationError::AlreadyMember) => {
            AppError::refused(Refusal::AlreadyMember)
        }
        ClientError::Invalid(ValidationError::ChangedSince) => AppError::refused(Refusal::Outdated),
        ClientError::Invalid(ValidationError::InvalidLink) => {
            AppError::refused(Refusal::InvalidLink)
        }
        ClientError::Invalid(
            ValidationError::Empty { .. }
            | ValidationError::TooLong { .. }
            | ValidationError::NeedTooShort { .. },
        ) => AppError::refused(Refusal::Unreadable),
        ClientError::Invalid(ValidationError::NotAgreed) => AppError::refused(Refusal::NotAgreed),
        ClientError::Invalid(
            ValidationError::PrivateWordsTooShort { .. }
            | ValidationError::TooManyPrivateWords { .. },
        ) => AppError::refused(Refusal::PrivateWords),
        ClientError::NobodyInvited | ClientError::Invalid(_) => AppError::rule(&error),
        ClientError::Store(error) => AppError::failed(&error, doing),
        ClientError::Repository(error) => AppError::failed(&error, doing),
    }
}

/// Sends a prospect's message to the owner. `website` is a field nobody
/// sees: what fills it is not a person, and is thanked all the same.
#[server]
pub(crate) async fn send_contact_request(
    first_name: String,
    last_name: String,
    email: String,
    company: Option<String>,
    need: String,
    website: Option<String>,
    language: Locale,
) -> Result<(), AppError> {
    use client_application::SendContactRequest;
    use sk_kernel::CommandHandler;

    use crate::server::session::{app_state, origin};
    use crate::shared::error::Refusal;

    if website.is_some_and(|website| !website.is_empty()) {
        tracing::info!("a robot filled the contact form");
        return Ok(());
    }

    let state = app_state()?;

    if !state.contact_guard.admits(origin().await).await {
        return Err(AppError::refused(Refusal::TooOften));
    }

    state
        .client_writer
        .inner()
        .handle(SendContactRequest {
            first_name,
            last_name,
            email,
            company,
            need,
            language: language.into(),
        })
        .await
        .map_err(|error| failure(error, "receive a contact request"))
}

/// The requests: those waiting for an answer first, then the latest.
#[server]
pub(crate) async fn list_contact_requests() -> Result<Vec<RequestView>, AppError> {
    use client_application::ListContactRequests;
    use sk_kernel::QueryHandler;

    use super::RequestState;
    use crate::server::session::{actor, app_state};

    let actor = actor().await?;
    let mut requests: Vec<RequestView> = app_state()?
        .clients
        .handle(ListContactRequests { actor })
        .await
        .map_err(|error| failure(error, "list the contact requests"))?
        .into_iter()
        .map(RequestView::from)
        .collect();
    requests.sort_by_key(|request| request.state != RequestState::Received);
    Ok(requests)
}

/// Opens the space a request asked for. Answers the addresses whose
/// invitation did not leave.
// JSON carries the people as a list.
#[server(input = leptos::server_fn::codec::Json)]
pub(crate) async fn accept_request(entry: AcceptEntry) -> Result<Vec<String>, AppError> {
    use client_application::{AcceptRequest, NewMember};
    use sk_kernel::CommandHandler;

    use crate::server::session::{actor, app_state};

    let accepted = app_state()?
        .client_writer
        .handle(AcceptRequest {
            actor: actor().await?,
            id: entry.request,
            organisation: entry.organisation,
            members: entry.people.into_iter().map(NewMember::from).collect(),
        })
        .await
        .map_err(|error| failure(error, "accept a contact request"))?;
    Ok(accepted.undelivered)
}

/// Declines a request, telling its author when `tell` says so.
#[server]
pub(crate) async fn decline_request(
    id: String,
    tell: bool,
    note: Option<String>,
) -> Result<(), AppError> {
    use client_application::DeclineRequest;
    use sk_kernel::CommandHandler;

    use crate::server::session::{actor, app_state};

    app_state()?
        .client_writer
        .handle(DeclineRequest {
            actor: actor().await?,
            id,
            tell,
            note,
        })
        .await
        .map(|_| ())
        .map_err(|error| failure(error, "decline a contact request"))
}

/// Every organisation, by name.
#[server]
pub(crate) async fn list_organisations() -> Result<Vec<OrganisationView>, AppError> {
    use client_application::ListOrganisations;
    use sk_kernel::QueryHandler;

    use crate::server::session::{actor, app_state};

    let actor = actor().await?;
    let organisations = app_state()?
        .clients
        .handle(ListOrganisations { actor })
        .await
        .map_err(|error| failure(error, "list the organisations"))?;
    Ok(organisations
        .into_iter()
        .map(OrganisationView::from)
        .collect())
}

#[cfg(feature = "ssr")]
fn account(id: &str) -> Result<uuid::Uuid, AppError> {
    id.parse().map_err(|_| AppError::not_found())
}

/// Sends a member the link into their space again.
#[server]
pub(crate) async fn resend_member_invitation(
    organisation: String,
    member: String,
) -> Result<(), AppError> {
    use client_application::ResendMemberInvitation;
    use sk_kernel::CommandHandler;

    use crate::server::session::{actor, app_state};

    app_state()?
        .client_writer
        .handle(ResendMemberInvitation {
            actor: actor().await?,
            organisation,
            account: account(&member)?,
        })
        .await
        .map(|_| ())
        .map_err(|error| failure(error, "invite a client again"))
}

/// Takes someone out of an organisation.
#[server]
pub(crate) async fn remove_member(organisation: String, member: String) -> Result<(), AppError> {
    use client_application::RemoveMember;
    use sk_kernel::CommandHandler;

    use crate::server::session::{actor, app_state};

    app_state()?
        .client_writer
        .handle(RemoveMember {
            actor: actor().await?,
            organisation,
            account: account(&member)?,
        })
        .await
        .map(|_| ())
        .map_err(|error| failure(error, "remove a client"))
}
