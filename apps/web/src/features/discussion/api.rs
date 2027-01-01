#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

use leptos::prelude::*;

use super::CommentView;
use crate::i18n::Locale;
use crate::shared::error::AppError;

/// Maps a refused or failed discussion use case to the browser's answer.
#[cfg(feature = "ssr")]
pub(super) fn failure(error: discussion_application::DiscussionError, doing: &str) -> AppError {
    use discussion_application::DiscussionError;
    use discussion_domain::ValidationError;

    use crate::shared::error::Refusal;

    match error {
        DiscussionError::Denied(_) => AppError::forbidden(),
        DiscussionError::UnknownComment
        | DiscussionError::UnknownTarget
        | DiscussionError::Invalid(ValidationError::WrongState) => AppError::not_found(),
        DiscussionError::Blocked => AppError::refused(Refusal::Blocked),
        DiscussionError::TooMany { again } => {
            AppError::refused(Refusal::CommentsUntil(again.into()))
        }
        DiscussionError::Figure(problem) => AppError::figure(problem),
        DiscussionError::Invalid(ValidationError::Markup(_)) => {
            AppError::refused(Refusal::CommentMarkup)
        }
        DiscussionError::Invalid(ValidationError::Empty | ValidationError::TooLong { .. }) => {
            AppError::refused(Refusal::Unreadable)
        }
        DiscussionError::Invalid(ValidationError::TooLate) => AppError::refused(Refusal::TooLate),
        DiscussionError::OwnerBlocked => AppError::rule(&error),
        DiscussionError::Repository(error) => AppError::failed(&error, doing),
    }
}

/// The discussion under a page being drawn. The page is worth reading
/// without it: a failure goes to the log.
#[cfg(feature = "ssr")]
pub(crate) async fn discussion_about(
    kind: discussion_domain::TargetKind,
    id: uuid::Uuid,
    state: &crate::server::AppState,
    actor: &sk_kernel::Actor,
) -> Option<super::DiscussionView> {
    use discussion_application::ReadDiscussion;
    use discussion_domain::Target;
    use sk_kernel::QueryHandler;

    let target = Target { kind, id };
    state
        .discussions
        .handle(ReadDiscussion {
            actor: actor.clone(),
            target,
        })
        .await
        .inspect_err(|error| tracing::error!(%error, "cannot read a discussion"))
        .ok()
        .map(|discussion| super::DiscussionView::of(target, discussion))
}

/// Comments `target`, or answers one of its comments.
#[server]
pub(crate) async fn write_comment(
    target: String,
    answers: Option<String>,
    text: String,
    language: Locale,
) -> Result<CommentView, AppError> {
    use discussion_application::WriteComment;
    use sk_kernel::CommandHandler;

    use crate::server::session::{actor, app_state};

    app_state()?
        .discussion_writer
        .inner()
        .handle(WriteComment {
            actor: actor().await?,
            target: target.parse().map_err(|_| AppError::not_found())?,
            answers,
            text,
            language: language.into(),
        })
        .await
        .map(Into::into)
        .map_err(|error| failure(error, "publish a comment"))
}

#[server]
pub(crate) async fn correct_comment(id: String, text: String) -> Result<CommentView, AppError> {
    use discussion_application::CorrectComment;
    use sk_kernel::CommandHandler;

    use crate::server::session::{actor, app_state};

    app_state()?
        .discussion_writer
        .inner()
        .handle(CorrectComment {
            actor: actor().await?,
            id,
            text,
        })
        .await
        .map(Into::into)
        .map_err(|error| failure(error, "correct a comment"))
}

#[server]
pub(crate) async fn withdraw_comment(id: String) -> Result<(), AppError> {
    use discussion_application::WithdrawComment;
    use sk_kernel::CommandHandler;

    use crate::server::session::{actor, app_state};

    app_state()?
        .discussion_writer
        .inner()
        .handle(WithdrawComment {
            actor: actor().await?,
            id,
        })
        .await
        .map_err(|error| failure(error, "take a comment back"))
}

/// Points a comment out to the owner; visitors may too, a few times an hour.
#[server]
pub(crate) async fn report_comment(id: String, reason: String) -> Result<(), AppError> {
    use discussion_application::ReportComment;
    use sk_kernel::CommandHandler;

    use crate::server::session::{actor, app_state, origin};
    use crate::shared::error::Refusal;

    let state = app_state()?;

    if !state.report_guard.admits(origin().await).await {
        return Err(AppError::refused(Refusal::TooOften));
    }

    state
        .discussion_writer
        .inner()
        .handle(ReportComment {
            actor: actor().await?,
            id,
            reason,
        })
        .await
        .map_err(|error| failure(error, "report a comment"))
}

/// Whether whoever is signed in is told by email of the answers they get.
#[server]
pub(crate) async fn wants_answer_news() -> Result<bool, AppError> {
    use discussion_application::WantsAnswerNews;
    use sk_kernel::QueryHandler;

    use crate::server::session::{actor, app_state};

    let actor = actor().await?;

    // The account page asks before it knows who reads it.
    if actor.signed_in().is_err() {
        return Err(AppError::Forbidden);
    }

    app_state()?
        .discussions
        .handle(WantsAnswerNews { actor })
        .await
        .map_err(|error| failure(error, "read a choice of emails"))
}

#[server]
pub(crate) async fn choose_answer_news(wanted: bool) -> Result<(), AppError> {
    use discussion_application::ChooseAnswerNews;
    use sk_kernel::CommandHandler;

    use crate::server::session::{actor, app_state};

    app_state()?
        .discussion_writer
        .inner()
        .handle(ChooseAnswerNews {
            actor: actor().await?,
            wanted,
        })
        .await
        .map_err(|error| failure(error, "keep a choice of emails"))
}
