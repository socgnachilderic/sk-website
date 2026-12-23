//! Everything about the owner's applications at once: the presentations,
//! what was sent from each and every invitation. The dashboard, the list of
//! presentations and the invitations page each draw it their own way.

use identity_application::invitations::{InvitationDto, ListInvitations};
use resume_application::presentation::{ListPresentations, PresentationDto};
use resume_application::sent::{ListSent, SentSummaryDto};
use sk_kernel::{Actor, QueryHandler};

use super::session::app_state;

/// What was sent, with the presentation it was sent from.
pub(crate) type Sent = Vec<(String, SentSummaryDto)>;

/// Why the applications could not be read.
#[derive(Debug)]
pub(crate) enum ApplicationsError {
    State,
    Presentations(resume_application::ResumeError),
    Invitations(identity_application::IdentityError),
}

impl std::fmt::Display for ApplicationsError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::State => "no application state",
            Self::Presentations(_) => "cannot read the presentations",
            Self::Invitations(_) => "cannot read the invitations",
        })
    }
}

impl std::error::Error for ApplicationsError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::State => None,
            Self::Presentations(error) => Some(error),
            Self::Invitations(error) => Some(error),
        }
    }
}

/// The presentations, the latest changed first, what was sent from each,
/// and every invitation; only the owner may read them.
///
/// # Errors
///
/// When the caller is not the owner or a repository fails.
pub(crate) async fn applications(
    actor: Actor,
) -> Result<(Vec<PresentationDto>, Sent, Vec<InvitationDto>), ApplicationsError> {
    let state = app_state().map_err(|_| ApplicationsError::State)?;
    let presentations = state
        .presentations
        .handle(ListPresentations {
            actor: actor.clone(),
        })
        .await
        .map_err(ApplicationsError::Presentations)?;
    let mut sent = Vec::new();

    for presentation in &presentations {
        let from = state
            .read_sent_presentation
            .handle(ListSent {
                actor: actor.clone(),
                presentation: presentation.id.clone(),
            })
            .await
            .map_err(ApplicationsError::Presentations)?;
        sent.extend(
            from.into_iter()
                .map(|summary| (presentation.id.clone(), summary)),
        );
    }

    let invitations = state
        .invitations
        .handle(ListInvitations {
            actor,
            resources: None,
        })
        .await
        .map_err(ApplicationsError::Invitations)?;
    Ok((presentations, sent, invitations))
}
