#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

//! The projects done for the clients. The use cases decide who does what:
//! the owner leads a project, its organisation approves the phases.

use leptos::prelude::*;

use super::{
    AnswerEntry, BoardEntry, BoardView, DocumentView, ProjectEntry, ProjectView, StepEntry,
};
use crate::shared::error::AppError;

/// Every project the reader follows, the latest opened first.
#[server]
pub(crate) async fn list_projects() -> Result<Vec<ProjectView>, AppError> {
    use client_application::{CountUnread, ListProjects};
    use sk_kernel::QueryHandler;

    use super::api::failure;
    use crate::server::session::{actor, app_state};

    let actor = actor().await?;
    let state = app_state()?;
    let unread = state
        .conversations
        .handle(CountUnread {
            actor: actor.clone(),
        })
        .await
        .map_err(|error| failure(error, "count the messages unread"))?;
    let projects = state
        .projects
        .handle(ListProjects { actor })
        .await
        .map_err(|error| failure(error, "list the projects"))?;
    Ok(projects
        .into_iter()
        .map(|project| {
            let unread = unread.get(&project.id).copied().unwrap_or_default();
            ProjectView {
                unread,
                ..project.into()
            }
        })
        .collect())
}

/// One project, for the owner and its organisation.
#[server]
pub(crate) async fn fetch_project(id: String) -> Result<ProjectView, AppError> {
    use client_application::{CountUnread, GetHistory, GetProject};
    use sk_kernel::QueryHandler;

    use super::api::failure;
    use crate::server::session::{actor, app_state};

    let actor = actor().await?;
    let state = app_state()?;
    let project = state
        .projects
        .handle(GetProject {
            actor: actor.clone(),
            id: id.clone(),
        })
        .await
        .map_err(|error| failure(error, "read a project"))?;
    let history = state
        .projects
        .handle(GetHistory {
            actor: actor.clone(),
            project: id,
        })
        .await
        .map_err(|error| failure(error, "read the history of a project"))?;
    let unread = state
        .conversations
        .handle(CountUnread { actor })
        .await
        .map_err(|error| failure(error, "count the messages unread"))?;
    // Beyond its decisions, something was exchanged.
    let removable = project.removable && history.len() == project.history.len();
    Ok(ProjectView {
        unread: unread.get(&project.id).copied().unwrap_or_default(),
        history: history.into_iter().map(Into::into).collect(),
        removable,
        ..project.into()
    })
}

/// Opens a project for an organisation, and answers its identifier.
#[server(input = leptos::server_fn::codec::Json)]
pub(crate) async fn open_project(
    organisation: String,
    entry: ProjectEntry,
) -> Result<String, AppError> {
    use client_application::OpenProject;
    use sk_kernel::CommandHandler;

    use super::api::failure;
    use crate::server::session::{actor, app_state};

    app_state()?
        .project_writer
        .handle(OpenProject {
            actor: actor().await?,
            organisation,
            name: entry.name,
            summary: Some(entry.summary),
            phase: entry.phase.into(),
        })
        .await
        .map(|project| project.id)
        .map_err(|error| failure(error, "open a project"))
}

/// Names a project otherwise.
#[server]
pub(crate) async fn rename_project(
    project: String,
    name: String,
    summary: Option<String>,
) -> Result<(), AppError> {
    use client_application::RenameProject;
    use sk_kernel::CommandHandler;

    use super::api::failure;
    use crate::server::session::{actor, app_state};

    app_state()?
        .project_writer
        .handle(RenameProject {
            actor: actor().await?,
            project,
            name,
            summary,
        })
        .await
        .map(|_| ())
        .map_err(|error| failure(error, "rename a project"))
}

/// Leads a project one step further.
#[server(input = leptos::server_fn::codec::Json)]
pub(crate) async fn move_project(project: String, step: StepEntry) -> Result<(), AppError> {
    use client_application::MoveProject;
    use sk_kernel::CommandHandler;

    use super::api::failure;
    use crate::server::session::{actor, app_state};

    app_state()?
        .project_writer
        .handle(MoveProject {
            actor: actor().await?,
            project,
            step: step.into(),
        })
        .await
        .map(|_| ())
        .map_err(|error| failure(error, "lead a project"))
}

/// The client's answer to the deliverables of a phase. `seen` is how many
/// lines of history they had before them.
#[server(input = leptos::server_fn::codec::Json)]
pub(crate) async fn answer_phase(
    project: String,
    answer: AnswerEntry,
    seen: usize,
) -> Result<(), AppError> {
    use client_application::AnswerPhase;
    use sk_kernel::CommandHandler;

    use super::api::failure;
    use crate::server::session::{actor, app_state};

    app_state()?
        .project_writer
        .handle(AnswerPhase {
            actor: actor().await?,
            project,
            answer: answer.into(),
            seen,
        })
        .await
        .map(|_| ())
        .map_err(|error| failure(error, "answer a phase"))
}

/// Removes a project the client was never handed anything for.
#[server]
pub(crate) async fn remove_project(project: String) -> Result<(), AppError> {
    use client_application::RemoveProject;
    use sk_kernel::CommandHandler;

    use super::api::failure;
    use crate::server::session::{actor, app_state};

    app_state()?
        .project_writer
        .handle(RemoveProject {
            actor: actor().await?,
            project,
        })
        .await
        .map(|_| ())
        .map_err(|error| failure(error, "remove a project"))
}

/// The owner's board for a project.
#[server]
pub(crate) async fn fetch_board(project: String) -> Result<BoardView, AppError> {
    use client_application::GetBoard;
    use sk_kernel::QueryHandler;

    use super::api::failure;
    use crate::server::session::{actor, app_state};

    let actor = actor().await?;
    app_state()?
        .boards
        .handle(GetBoard { actor, project })
        .await
        .map(BoardView::from)
        .map_err(|error| failure(error, "read a board"))
}

/// Changes a project's board, and answers it as it is then.
#[server(input = leptos::server_fn::codec::Json)]
pub(crate) async fn change_board(
    project: String,
    change: BoardEntry,
) -> Result<BoardView, AppError> {
    use client_application::ChangeBoard;
    use sk_kernel::CommandHandler;

    use super::api::failure;
    use crate::server::session::{actor, app_state};

    app_state()?
        .board_writer
        .handle(ChangeBoard {
            actor: actor().await?,
            project,
            change: change.into(),
        })
        .await
        .map(BoardView::from)
        .map_err(|error| failure(error, "change a board"))
}

/// The documents of a project, the last handed over first.
#[server]
pub(crate) async fn fetch_documents(project: String) -> Result<Vec<DocumentView>, AppError> {
    use client_application::ListDocuments;
    use sk_kernel::QueryHandler;

    use super::api::failure;
    use crate::server::session::{actor, app_state};

    let actor = actor().await?;
    app_state()?
        .documents
        .handle(ListDocuments { actor, project })
        .await
        .map(|documents| documents.into_iter().map(Into::into).collect())
        .map_err(|error| failure(error, "list the documents of a project"))
}
