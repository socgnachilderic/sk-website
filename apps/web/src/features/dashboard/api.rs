#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

//! The owner's dashboard: one server function gathering what the use cases
//! of several contexts return, drawn by `board::draw`.

use leptos::prelude::*;

use super::DashboardView;
use crate::i18n::Locale;
use crate::shared::error::AppError;

/// Logs a failed use case where it is mapped, and answers without detail.
#[cfg(feature = "ssr")]
fn failed(error: impl std::fmt::Debug, reading: &'static str) -> AppError {
    AppError::failed(&error, &format!("read {reading} for the dashboard"))
}

/// The dashboard as it stands now, in `language` for what is told in one
/// language (the résumé's catalogue, the reading notebook). Anyone but the
/// owner is sent to the sign-in page.
#[server]
pub(crate) async fn fetch_dashboard(language: Locale) -> Result<DashboardView, AppError> {
    use super::board::{Ledger, draw};
    use crate::server::applications::applications;
    use crate::server::session::owner_or_sign_in;

    let actor = owner_or_sign_in(language).await?;
    let language = sk_kernel::Language::from(language);
    let (presentations, sent, invitations) = applications(actor.clone())
        .await
        .map_err(|error| failed(error, "the applications"))?;
    let ledger = Ledger {
        presentations,
        sent,
        invitations,
        site: site(actor.clone(), language).await?,
        waiting: waiting(actor, language).await?,
    };
    Ok(draw(&ledger, chrono::Utc::now()))
}

/// Who wrote and waits for the owner.
#[cfg(feature = "ssr")]
async fn waiting(
    actor: sk_kernel::Actor,
    language: sk_kernel::Language,
) -> Result<super::board::Waiting, AppError> {
    use client_application::{CountUnread, ListContactRequests, ListProjects};
    use discussion_application::ListComments;
    use discussion_domain::State;
    use sk_kernel::QueryHandler;

    use super::board::{UnreadThread, Waiting};
    use crate::server::session::app_state;

    let state = app_state()?;
    let requests = state
        .clients
        .handle(ListContactRequests {
            actor: actor.clone(),
        })
        .await
        .map_err(|error| failed(error, "the contact requests"))?;
    let unread = state
        .conversations
        .handle(CountUnread {
            actor: actor.clone(),
        })
        .await
        .map_err(|error| failed(error, "the clients' messages"))?;
    let projects = state
        .projects
        .handle(ListProjects {
            actor: actor.clone(),
        })
        .await
        .map_err(|error| failed(error, "the clients' projects"))?;
    let comments = state
        .discussions
        .handle(ListComments { actor, language })
        .await
        .map_err(|error| failed(error, "the comments"))?;
    Ok(Waiting {
        requests,
        threads: projects
            .into_iter()
            .map(|project| UnreadThread {
                count: unread.get(&project.id).copied().unwrap_or_default(),
                project: project.id,
                name: project.name,
                organisation: project.organisation_name,
            })
            .collect(),
        comments: comments
            .iter()
            .filter(|line| line.state == State::Waiting)
            .count(),
        reported: comments
            .iter()
            .filter(|line| !line.reports.is_empty())
            .count(),
    })
}

/// What the public site shows now.
#[cfg(feature = "ssr")]
async fn site(
    actor: sk_kernel::Actor,
    language: sk_kernel::Language,
) -> Result<super::model::SiteView, AppError> {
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
            .filter(|project| project.visibility.is_public())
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
