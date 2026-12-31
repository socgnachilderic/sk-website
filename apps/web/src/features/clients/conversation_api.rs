#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

//! The thread of a project, and what each person wants to be told by email.

use leptos::prelude::*;

use super::{MessageView, NewsTopic, ThreadView};
use crate::shared::error::AppError;
use crate::shared::i18n::Moment;

/// The last messages of a project, or those before a moment.
#[server]
pub(crate) async fn fetch_thread(
    project: String,
    before: Option<Moment>,
) -> Result<ThreadView, AppError> {
    use client_application::ReadThread;
    use sk_kernel::QueryHandler;

    use super::api::failure;
    use crate::server::session::{actor, app_state};

    let actor = actor().await?;
    app_state()?
        .conversations
        .handle(ReadThread {
            actor,
            project,
            before: before.map(Into::into),
        })
        .await
        .map(ThreadView::from)
        .map_err(|error| failure(error, "read a thread"))
}

#[server]
pub(crate) async fn send_message(project: String, text: String) -> Result<MessageView, AppError> {
    use client_application::SendMessage;
    use sk_kernel::CommandHandler;

    use super::api::failure;
    use crate::server::session::{actor, app_state};

    let actor = actor().await?;
    app_state()?
        .message_writer
        .handle(SendMessage {
            actor,
            project,
            text,
        })
        .await
        .map(|sent| sent.message.into())
        .map_err(|error| failure(error, "send a message"))
}

/// The reader has the thread before them, down to that moment.
#[server]
pub(crate) async fn mark_thread_read(project: String, until: Moment) -> Result<(), AppError> {
    use client_application::MarkRead;
    use sk_kernel::CommandHandler;

    use super::api::failure;
    use crate::server::session::{actor, app_state};

    let actor = actor().await?;
    app_state()?
        .conversations
        .handle(MarkRead {
            actor,
            project,
            until: until.into(),
        })
        .await
        .map_err(|error| failure(error, "mark a thread as read"))
}

/// What the account signed in is told of by email.
#[server]
pub(crate) async fn fetch_wanted_news() -> Result<Vec<NewsTopic>, AppError> {
    use client_application::GetWantedNews;
    use sk_kernel::QueryHandler;

    use super::api::failure;
    use crate::server::session::{actor, app_state};

    let actor = actor().await?;
    app_state()?
        .conversations
        .handle(GetWantedNews { actor })
        .await
        .map(|topics| topics.into_iter().map(Into::into).collect())
        .map_err(|error| failure(error, "read what someone wants to be told of"))
}

// JSON carries an empty list: someone may want no email at all.
#[server(input = leptos::server_fn::codec::Json)]
pub(crate) async fn choose_news(wanted: Vec<NewsTopic>) -> Result<(), AppError> {
    use client_application::ChooseNews;
    use sk_kernel::CommandHandler;

    use super::api::failure;
    use crate::server::session::{actor, app_state};

    let actor = actor().await?;
    app_state()?
        .conversations
        .handle(ChooseNews {
            actor,
            wanted: wanted.into_iter().map(Into::into).collect(),
        })
        .await
        .map_err(|error| failure(error, "choose what to be told of"))
}
