#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

//! The client's side: entering the space, and inviting colleagues.

use leptos::prelude::*;

use super::{PersonEntry, SpaceView};
use crate::i18n::Locale;
use crate::shared::error::AppError;

/// What the client space shows to whoever opens it.
#[server]
pub(crate) async fn fetch_client_space() -> Result<SpaceView, AppError> {
    use client_application::MyOrganisations;
    use sk_kernel::{Grant, QueryHandler};

    use super::OrganisationView;
    use super::api::failure;
    use crate::features::invitations::pending_link;
    use crate::server::session::{actor, app_state};

    let actor = actor().await?;

    if actor.holds(Grant::Owner) {
        return Ok(SpaceView::Owner);
    }

    if actor.signed_in().is_err() {
        return Ok(SpaceView::Visitor(pending_link().await?));
    }

    let organisations = app_state()?
        .clients
        .handle(MyOrganisations { actor })
        .await
        .map_err(|error| failure(error, "open the client space"))?;
    Ok(SpaceView::Open(
        organisations
            .into_iter()
            .map(OrganisationView::from)
            .collect(),
    ))
}

/// Emails a client the link that signs them in. The answer never tells
/// whether the address is known.
#[server]
pub(crate) async fn send_client_link(email: String) -> Result<(), AppError> {
    crate::features::invitations::send_link(email, true).await
}

/// Invites someone into an organisation's space: the owner, or a member.
#[server(input = leptos::server_fn::codec::Json)]
pub(crate) async fn invite_member(
    organisation: String,
    person: PersonEntry,
    language: Locale,
) -> Result<(), AppError> {
    use client_application::InviteMember;
    use sk_kernel::CommandHandler;

    use super::api::failure;
    use crate::server::session::{actor, app_state};

    app_state()?
        .client_writer
        .handle(InviteMember {
            actor: actor().await?,
            organisation,
            member: person.into(),
            language: language.into(),
        })
        .await
        .map(|_| ())
        .map_err(|error| failure(error, "invite a client"))
}
