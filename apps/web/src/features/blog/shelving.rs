//! Putting articles away: the archive, the trash, and deleting for good.

#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

use leptos::prelude::*;

use super::Form;
use crate::features::shelf::ShelfMove;
use crate::shared::error::AppError;

/// Moves an article on its shelf: into the archive or out of it, into the
/// trash or out of it, or out of the trash for good.
#[server]
pub(crate) async fn shelve_article(id: String, motion: ShelfMove) -> Result<(), AppError> {
    use blog_application::commands::{
        ArchiveArticle, DeleteArticle, RestoreArticle, TrashArticle, UnarchiveArticle,
    };
    use sk_kernel::CommandHandler;

    use super::writing::{article_id, failure, forget};
    use crate::server::session::{actor, app_state};

    let (writer, actor, id) = (app_state()?.blog_writer, actor().await?, article_id(&id)?);

    match motion {
        ShelfMove::Archive => writer.handle(ArchiveArticle { actor, id }).await,
        ShelfMove::Unarchive => writer.handle(UnarchiveArticle { actor, id }).await,
        ShelfMove::Trash => writer.handle(TrashArticle { actor, id }).await,
        ShelfMove::Restore => writer.handle(RestoreArticle { actor, id }).await,
        ShelfMove::Delete => writer.handle(DeleteArticle { actor, id }).await,
    }
    .map_err(|error| failure(error, "move the article"))?;

    forget()
}

/// Deletes for good every article, or every workshop, in the trash; answers
/// how many.
#[server]
pub(crate) async fn empty_article_trash(form: Form) -> Result<usize, AppError> {
    use blog_application::commands::EmptyTrash;
    use sk_kernel::CommandHandler;

    use super::writing::{failure, forget};
    use crate::server::session::{actor, app_state};

    let deleted = app_state()?
        .blog_writer
        .handle(EmptyTrash {
            actor: actor().await?,
            form: form.into(),
        })
        .await
        .map_err(|error| failure(error, "empty the trash"))?;
    forget()?;
    Ok(deleted.len())
}
