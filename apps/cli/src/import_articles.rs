//! `import-articles` command: imports the topics and articles of a content
//! folder.

use std::path::Path;
use std::sync::Arc;

use blog_application::commands::ImportArticlesHandler;
use blog_infrastructure::postgres::PgBlogRepository;
use sk_kernel::CommandHandler;
use sqlx::PgPool;

use crate::article_files::read_articles;

pub(crate) async fn run(pool: PgPool, folder: &Path) -> anyhow::Result<()> {
    let command = read_articles(folder)?;
    let report = ImportArticlesHandler::new(Arc::new(PgBlogRepository::new(pool)))
        .handle(command)
        .await?;
    tracing::info!(
        topics = report.topics,
        articles = report.articles,
        drafts = report.drafts,
        "articles imported"
    );
    Ok(())
}
