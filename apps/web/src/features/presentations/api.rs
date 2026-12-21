#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

//! The owner's presentations. Every use case checks the owner's grant
//! itself; a refusal answers `403 Forbidden`.

use leptos::prelude::*;

use super::{EditorView, PresentationLine, PresentationView, SelectionView};
use crate::features::invitations::SentPresentationView;
use crate::features::listing::{ListQuery, Listing};

/// Maps a refused or failed use case to the answer the browser gets.
#[cfg(feature = "ssr")]
fn failure(error: resume_application::ResumeError, doing: &'static str) -> ServerFnError {
    use resume_application::ResumeError;

    use crate::server::session;

    match error {
        ResumeError::AccessDenied(_) => {
            session::forbid();
            ServerFnError::new("only the owner prepares presentations")
        }
        ResumeError::Repository(error) => {
            tracing::error!(?error, "cannot {doing}");
            ServerFnError::new(format!("cannot {doing}"))
        }
        refused => {
            if let Some(response) = use_context::<leptos_axum::ResponseOptions>() {
                response.set_status(axum::http::StatusCode::UNPROCESSABLE_ENTITY);
            }
            ServerFnError::new(refused.to_string())
        }
    }
}

#[cfg(feature = "ssr")]
fn language_of(code: &str) -> Result<sk_kernel::Language, ServerFnError> {
    code.parse()
        .map_err(|error: sk_kernel::UnknownLanguage| ServerFnError::new(error.to_string()))
}

/// Every presentation, the latest changed first. Anyone but the owner is
/// sent to the sign-in page in `language`.
#[server]
pub(crate) async fn fetch_presentations(
    language: String,
) -> Result<Vec<PresentationView>, ServerFnError> {
    use resume_application::presentation::ListPresentations;
    use sk_kernel::QueryHandler;

    use crate::server::session::{app_state, owner_or_sign_in};

    let actor = owner_or_sign_in(&language).await?;
    let presentations = app_state()?
        .presentations
        .handle(ListPresentations { actor })
        .await
        .map_err(|error| failure(error, "list the presentations"))?;
    Ok(presentations
        .into_iter()
        .map(PresentationView::from)
        .collect())
}

/// A page of the presentations, with what came of their invitations: the
/// list's lines, filtered by title and language and sorted as `query` asks.
// JSON carries the query as one value.
#[server(input = leptos::server_fn::codec::Json)]
pub(crate) async fn list_presentation_lines(
    language: String,
    query: ListQuery,
) -> Result<Listing<PresentationLine>, ServerFnError> {
    use sk_kernel::PageRequest;

    use super::listing::RULES;
    use crate::server::applications::applications;
    use crate::server::session::owner_or_sign_in;

    let actor = owner_or_sign_in(&language).await?;
    let (presentations, sent, invitations) = applications(actor).await.map_err(|error| {
        tracing::error!(?error, "cannot list the presentations");
        ServerFnError::new("cannot list the presentations")
    })?;
    let lines = PresentationLine::lines(presentations, &sent, &invitations);
    Ok(query.serve(lines, &RULES, PageRequest::DEFAULT_SIZE))
}

/// What a recruiter would read of the presentation being composed, as the
/// catalogue stands now: the editor's preview. Nothing is saved.
// JSON keeps an empty list of selections, which a form body drops.
#[server(input = leptos::server_fn::codec::Json)]
pub(crate) async fn preview_presentation(
    language: String,
    title: String,
    hook: Option<String>,
    selections: Vec<SelectionView>,
) -> Result<SentPresentationView, ServerFnError> {
    use resume_application::sent::PreviewPresentation;
    use sk_kernel::QueryHandler;

    use crate::server::session::{actor, app_state};
    use crate::shared::i18n::Date;

    let content = app_state()?
        .preview_presentation
        .handle(PreviewPresentation {
            actor: actor().await?,
            language: language_of(&language)?,
            hook,
            selections: selections.into_iter().map(Into::into).collect(),
        })
        .await
        .map_err(|error| failure(error, "preview the presentation"))?;
    Ok(SentPresentationView::of(
        String::new(),
        title,
        language,
        Date::from(chrono::Utc::now()),
        content,
    ))
}

/// A presentation and what it can be made of, in its own language; `None`
/// when none has this identifier.
#[server]
pub(crate) async fn fetch_presentation_editor(
    language: String,
    id: String,
) -> Result<Option<EditorView>, ServerFnError> {
    use resume_application::presentation::{GetComposer, GetPresentation};
    use sk_kernel::QueryHandler;

    use super::ChoiceView;
    use crate::server::session::{app_state, owner_or_sign_in};

    let actor = owner_or_sign_in(&language).await?;
    let state = app_state()?;
    let Some(presentation) = state
        .presentations
        .handle(GetPresentation {
            actor: actor.clone(),
            id,
        })
        .await
        .map_err(|error| failure(error, "read the presentation"))?
    else {
        return Ok(None);
    };
    let composer = state
        .presentations
        .handle(GetComposer {
            actor,
            language: presentation.language,
        })
        .await
        .map_err(|error| failure(error, "read the catalogue"))?;
    Ok(Some(EditorView {
        presentation: PresentationView::from(presentation),
        choices: composer.choices.into_iter().map(ChoiceView::from).collect(),
    }))
}

/// Starts an empty presentation; answers its identifier.
#[server]
pub(crate) async fn create_presentation(
    title: String,
    language: String,
) -> Result<String, ServerFnError> {
    use resume_application::presentation::SavePresentation;
    use sk_kernel::CommandHandler;

    use crate::server::session::{actor, app_state};

    let created = app_state()?
        .compose_presentation
        .handle(SavePresentation {
            actor: actor().await?,
            id: None,
            language: language_of(&language)?,
            title,
            hook: None,
            selections: Vec::new(),
        })
        .await
        .map_err(|error| failure(error, "create the presentation"))?;
    Ok(created.id)
}

/// Replaces a presentation with what the editor holds.
// JSON keeps an empty list of selections, which a form body drops.
#[server(input = leptos::server_fn::codec::Json)]
pub(crate) async fn save_presentation(
    id: String,
    language: String,
    title: String,
    hook: Option<String>,
    selections: Vec<SelectionView>,
) -> Result<PresentationView, ServerFnError> {
    use resume_application::presentation::SavePresentation;
    use sk_kernel::CommandHandler;

    use crate::server::session::{actor, app_state};

    let saved = app_state()?
        .compose_presentation
        .handle(SavePresentation {
            actor: actor().await?,
            id: Some(id),
            language: language_of(&language)?,
            title,
            hook,
            selections: selections.into_iter().map(Into::into).collect(),
        })
        .await
        .map_err(|error| failure(error, "save the presentation"))?;
    Ok(PresentationView::from(saved))
}

/// Copies a presentation under a new title; answers the copy's identifier.
#[server]
pub(crate) async fn duplicate_presentation(
    id: String,
    title: String,
) -> Result<String, ServerFnError> {
    use resume_application::presentation::DuplicatePresentation;
    use sk_kernel::CommandHandler;

    use crate::server::session::{actor, app_state};

    let copy = app_state()?
        .compose_presentation
        .handle(DuplicatePresentation {
            actor: actor().await?,
            id,
            title,
        })
        .await
        .map_err(|error| failure(error, "copy the presentation"))?;
    Ok(copy.id)
}

/// Moves a presentation on its shelf: into the archive or out of it, into
/// the trash or out of it, or out of the trash for good.
#[server]
pub(crate) async fn shelve_presentation(
    id: String,
    motion: crate::features::shelf::ShelfMove,
) -> Result<(), ServerFnError> {
    use resume_application::presentation::{
        ArchivePresentation, DeletePresentation, RestorePresentation, TrashPresentation,
        UnarchivePresentation,
    };
    use sk_kernel::CommandHandler;

    use crate::features::shelf::ShelfMove;
    use crate::server::session::{actor, app_state};

    let (writer, actor) = (app_state()?.compose_presentation, actor().await?);
    match motion {
        ShelfMove::Archive => writer.handle(ArchivePresentation { actor, id }).await,
        ShelfMove::Unarchive => writer.handle(UnarchivePresentation { actor, id }).await,
        ShelfMove::Trash => writer.handle(TrashPresentation { actor, id }).await,
        ShelfMove::Restore => writer.handle(RestorePresentation { actor, id }).await,
        ShelfMove::Delete => writer.handle(DeletePresentation { actor, id }).await,
    }
    .map(|_| ())
    .map_err(|error| failure(error, "move the presentation"))
}

/// Deletes for good every presentation in the trash; answers how many.
#[server]
pub(crate) async fn empty_presentation_trash() -> Result<usize, ServerFnError> {
    use resume_application::presentation::EmptyPresentationTrash;
    use sk_kernel::CommandHandler;

    use crate::server::session::{actor, app_state};

    app_state()?
        .compose_presentation
        .handle(EmptyPresentationTrash {
            actor: actor().await?,
        })
        .await
        .map(|deleted| deleted.len())
        .map_err(|error| failure(error, "empty the trash"))
}
