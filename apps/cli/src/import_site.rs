//! `import-reading` and `import-posts` commands: replace the reading
//! notebook and the publications put forward on the home page.

use std::path::Path;
use std::sync::Arc;

use site_application::commands::{ImportPostsHandler, ImportReadingHandler};
use site_infrastructure::postgres::{
    PgNotablePostRepository, PgQuoteRepository, PgReadingRepository,
};
use sk_kernel::CommandHandler;
use sqlx::PgPool;

use crate::edited::may_import;
use crate::site_files::{PostsFile, ReadingFile};

pub(crate) async fn reading(pool: PgPool, path: &Path, replace: bool) -> anyhow::Result<()> {
    if !may_import(&pool, &["book"], replace).await? {
        return Ok(());
    }

    let command = ReadingFile::read(path)?.into_command()?;
    let books = ImportReadingHandler::new(
        Arc::new(PgQuoteRepository::new(pool.clone())),
        Arc::new(PgReadingRepository::new(pool)),
    )
    .handle(command)
    .await?;
    tracing::info!(books, "reading notebook imported");
    Ok(())
}

pub(crate) async fn posts(pool: PgPool, path: &Path, replace: bool) -> anyhow::Result<()> {
    if !may_import(&pool, &["post"], replace).await? {
        return Ok(());
    }

    let command = PostsFile::read(path)?.into_command()?;
    let posts = ImportPostsHandler::new(Arc::new(PgNotablePostRepository::new(pool)))
        .handle(command)
        .await?;
    tracing::info!(posts, "notable posts imported");
    Ok(())
}
