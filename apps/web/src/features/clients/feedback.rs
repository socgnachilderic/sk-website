//! What a client says about the collaboration, and what they agree to show
//! of it. The use cases decide who reads and who publishes.

#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::i18n::Locale;
use crate::shared::error::AppError;
use crate::shared::i18n::Moment;

/// What someone said about the collaboration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct FeedbackView {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) text: String,
    pub(crate) language: Locale,
    pub(crate) written: Moment,
    /// When they agreed to it being published.
    pub(crate) agreed: Option<Moment>,
    /// The organisation they let appear beside their name.
    pub(crate) organisation: Option<String>,
    pub(crate) published: Option<Moment>,
}

/// The client's answer about their project being told as a case study.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct StoryAnswerView {
    pub(crate) agreed: bool,
    pub(crate) at: Moment,
    pub(crate) by: Option<String>,
}

/// Whether the project may be told as a case study.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct StoryView {
    pub(crate) asked: Moment,
    pub(crate) answer: Option<StoryAnswerView>,
    /// The words the client keeps out of it.
    pub(crate) kept_private: Vec<String>,
}

/// What a side reads about a project's feedback.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct FeedbackDeskView {
    /// Whether the reader leads the project: they publish, never write.
    pub(crate) leads: bool,
    pub(crate) feedback: Vec<FeedbackView>,
    pub(crate) story: Option<StoryView>,
    /// The case study drawn from the project, by its slug: for the owner.
    pub(crate) case_study: Option<String>,
}

/// What a member writes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct FeedbackEntry {
    pub(crate) text: String,
    pub(crate) language: Locale,
    pub(crate) agrees: bool,
    pub(crate) shows_organisation: bool,
}

#[cfg(feature = "ssr")]
mod from_the_context {
    use client_application::{FeedbackDto, StoryDto};

    use super::{FeedbackView, StoryAnswerView, StoryView};

    impl From<FeedbackDto> for FeedbackView {
        fn from(feedback: FeedbackDto) -> Self {
            Self {
                id: feedback.id,
                name: feedback.name,
                text: feedback.text,
                language: feedback.language.into(),
                written: feedback.written_at.into(),
                agreed: feedback.agreed_at.map(Into::into),
                organisation: feedback.organisation,
                published: feedback.published_at.map(Into::into),
            }
        }
    }

    impl From<StoryDto> for StoryView {
        fn from(story: StoryDto) -> Self {
            Self {
                asked: story.asked_at.into(),
                answer: story
                    .agreed
                    .zip(story.answered_at)
                    .map(|(agreed, at)| StoryAnswerView {
                        agreed,
                        at: at.into(),
                        by: story.client,
                    }),
                kept_private: story.kept_private,
            }
        }
    }
}

/// What was said about a project, and whether it may be told.
#[server]
pub(crate) async fn fetch_feedback(project: String) -> Result<FeedbackDeskView, AppError> {
    use client_application::ReadFeedback;
    use portfolio_application::queries::OwnerCaseStudies;
    use sk_kernel::{Grant, QueryHandler};

    use super::api::failure;
    use crate::server::session::{actor, app_state};

    let actor = actor().await?;
    let state = app_state()?;
    let leads = actor.holds(Grant::Owner);
    let read = state
        .feedback
        .handle(ReadFeedback {
            actor: actor.clone(),
            project: project.clone(),
        })
        .await
        .map_err(|error| failure(error, "read what a client said"))?;

    let case_study = if leads {
        state
            .portfolio_desk
            .handle(OwnerCaseStudies { actor })
            .await
            .map_err(|error| AppError::failed(&error, "find the case study of a project"))?
            .into_iter()
            .find(|line| {
                line.client_project
                    .is_some_and(|drawn| drawn.to_string() == project)
            })
            .map(|line| line.slug.to_string())
    } else {
        None
    };

    Ok(FeedbackDeskView {
        leads,
        feedback: read.feedback.into_iter().map(Into::into).collect(),
        story: read.story.map(Into::into),
        case_study,
    })
}

/// A member says what they think of the collaboration.
#[server(input = leptos::server_fn::codec::Json)]
pub(crate) async fn give_feedback(project: String, entry: FeedbackEntry) -> Result<(), AppError> {
    use client_application::GiveFeedback;
    use sk_kernel::{CommandHandler, ContentTopic};

    use super::api::failure;
    use crate::server::session::{actor, app_state};

    let state = app_state()?;
    state
        .feedback_writer
        .handle(GiveFeedback {
            actor: actor().await?,
            project,
            text: entry.text,
            language: entry.language.into(),
            agrees: entry.agrees,
            shows_organisation: entry.shows_organisation,
        })
        .await
        .map_err(|error| failure(error, "keep a feedback"))?;
    // It may have been published: what was agreed to changed.
    state.cache.forget(ContentTopic::Site);
    Ok(())
}

/// A member takes back what they said.
#[server]
pub(crate) async fn remove_feedback(project: String) -> Result<(), AppError> {
    use client_application::RemoveFeedback;
    use sk_kernel::{CommandHandler, ContentTopic};

    use super::api::failure;
    use crate::server::session::{actor, app_state};

    let state = app_state()?;
    state
        .feedback_writer
        .handle(RemoveFeedback {
            actor: actor().await?,
            project,
        })
        .await
        .map_err(|error| failure(error, "remove a feedback"))?;
    state.cache.forget(ContentTopic::Site);
    Ok(())
}

/// The owner publishes a feedback as a testimonial, or takes it off.
#[server]
pub(crate) async fn show_feedback(
    project: String,
    id: String,
    shown: bool,
) -> Result<(), AppError> {
    use client_application::ShowFeedback;
    use sk_kernel::{CommandHandler, ContentTopic};

    use super::api::failure;
    use crate::server::session::{actor, app_state};

    let state = app_state()?;
    state
        .feedback_writer
        .handle(ShowFeedback {
            actor: actor().await?,
            project,
            id,
            shown,
        })
        .await
        .map_err(|error| failure(error, "publish a testimonial"))?;
    state.cache.forget(ContentTopic::Site);
    Ok(())
}

/// The owner asks whether the project may be told as a case study.
#[server]
pub(crate) async fn ask_story(project: String) -> Result<(), AppError> {
    use client_application::AskStory;
    use sk_kernel::CommandHandler;

    use super::api::failure;
    use crate::server::session::{actor, app_state};

    app_state()?
        .feedback_writer
        .handle(AskStory {
            actor: actor().await?,
            project,
        })
        .await
        .map(|_| ())
        .map_err(|error| failure(error, "ask for a client's agreement"))
}

/// The client answers, or changes their answer: readers get the case study
/// as agreed at once.
#[server]
pub(crate) async fn answer_story(
    project: String,
    agrees: bool,
    /// The words to keep private, one per line.
    kept_private: String,
) -> Result<(), AppError> {
    use client_application::AnswerStory;
    use sk_kernel::{CommandHandler, ContentTopic};

    use super::api::failure;
    use crate::server::session::{actor, app_state};

    let state = app_state()?;
    state
        .feedback_writer
        .handle(AnswerStory {
            actor: actor().await?,
            project,
            agrees,
            kept_private: kept_private.lines().map(str::to_owned).collect(),
        })
        .await
        .map_err(|error| failure(error, "keep a client's agreement"))?;
    state.cache.forget(ContentTopic::Portfolio);
    Ok(())
}
