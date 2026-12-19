#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

//! The owner's dashboard: one server function gathering what the use cases
//! of several contexts return, drawn by `board::draw`.

use leptos::prelude::*;

use super::DashboardView;

/// Logs a failed use case where it is mapped, and answers without detail.
#[cfg(feature = "ssr")]
fn failed(error: impl std::fmt::Debug, reading: &'static str) -> ServerFnError {
    tracing::error!(?error, "cannot read {reading} for the dashboard");
    ServerFnError::new(format!("cannot read {reading}"))
}

/// The dashboard as it stands now, in `language` for what is told in one
/// language (the résumé's catalogue, the reading notebook). Anyone but the
/// owner is sent to the sign-in page.
#[server]
pub(crate) async fn fetch_dashboard(language: String) -> Result<DashboardView, ServerFnError> {
    use super::board::{Ledger, draw};
    use crate::server::session::owner_or_sign_in;

    let actor = owner_or_sign_in(&language).await?;
    let language: sk_kernel::Language = language
        .parse()
        .map_err(|error: sk_kernel::UnknownLanguage| ServerFnError::new(error.to_string()))?;
    let (presentations, sent, invitations) = applications(actor.clone()).await?;
    let ledger = Ledger {
        presentations,
        sent,
        invitations,
        site: site(actor, language).await?,
    };
    Ok(draw(&ledger, chrono::Utc::now()))
}

/// The presentations, what was sent from each, and every invitation.
#[cfg(feature = "ssr")]
async fn applications(
    actor: sk_kernel::Actor,
) -> Result<
    (
        Vec<resume_application::presentation::PresentationDto>,
        Vec<(String, resume_application::sent::SentSummaryDto)>,
        Vec<identity_application::invitations::InvitationDto>,
    ),
    ServerFnError,
> {
    use identity_application::invitations::ListInvitations;
    use resume_application::presentation::ListPresentations;
    use resume_application::sent::ListSent;
    use sk_kernel::QueryHandler;

    use crate::server::session::app_state;

    let state = app_state()?;
    let presentations = state
        .presentations
        .handle(ListPresentations {
            actor: actor.clone(),
        })
        .await
        .map_err(|error| failed(error, "the presentations"))?;
    let mut sent = Vec::new();
    for presentation in &presentations {
        let from = state
            .read_sent_presentation
            .handle(ListSent {
                actor: actor.clone(),
                presentation: presentation.id.clone(),
            })
            .await
            .map_err(|error| failed(error, "what was sent"))?;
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
        .map_err(|error| failed(error, "the invitations"))?;
    Ok((presentations, sent, invitations))
}

/// What the public site shows now.
#[cfg(feature = "ssr")]
async fn site(
    actor: sk_kernel::Actor,
    language: sk_kernel::Language,
) -> Result<super::model::SiteView, ServerFnError> {
    use portfolio_application::queries::ListCaseStudies;
    use resume_application::GetAvailabilities;
    use resume_application::catalogue::GetResume;
    use site_application::queries::GetReadingNotebook;
    use sk_kernel::QueryHandler;

    use crate::server::session::app_state;

    let state = app_state()?;
    let availabilities = state
        .get_availabilities
        .handle(GetAvailabilities)
        .await
        .map_err(|error| failed(error, "the availability"))?;
    let projects = state
        .portfolio
        .handle(ListCaseStudies {
            actor,
            language,
            technology: None,
            kind: None,
        })
        .await
        .map_err(|error| failed(error, "the case studies"))?;
    let resume = state
        .get_resume
        .handle(GetResume {
            language,
            angle: None,
        })
        .await
        .map_err(|error| failed(error, "the résumé"))?;
    let books = state
        .get_reading_notebook
        .handle(GetReadingNotebook { language })
        .await
        .map_err(|error| failed(error, "the reading notebook"))?;
    Ok(super::model::SiteView {
        availability_stated: !availabilities.is_empty(),
        case_studies: projects
            .case_studies
            .iter()
            .filter(|project| project.published)
            .count(),
        catalogue: resume.experiences.len()
            + resume.education.len()
            + resume.certifications.len()
            + resume
                .skill_groups
                .iter()
                .map(|group| group.skills.len())
                .sum::<usize>(),
        books: books.len(),
    })
}
