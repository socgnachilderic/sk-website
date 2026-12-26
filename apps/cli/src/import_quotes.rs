//! `import-quotes` command: imports the quotes of a content file.

use std::path::Path;
use std::sync::Arc;

use site_application::commands::ImportQuotesHandler;
use site_infrastructure::postgres::PgQuoteRepository;
use sk_kernel::CommandHandler;
use sqlx::PgPool;

use crate::edited::may_import;
use crate::quotes_file::QuotesFile;

pub(crate) async fn run(pool: PgPool, path: &Path, replace: bool) -> anyhow::Result<()> {
    if !may_import(&pool, &["quote", "journey_step"], replace).await? {
        return Ok(());
    }

    let command = QuotesFile::read(path)?.into_command()?;
    let report = ImportQuotesHandler::new(Arc::new(PgQuoteRepository::new(pool)))
        .handle(command)
        .await?;

    if let Some(steps) = report.journey_steps {
        tracing::info!(quotes = report.quotes, steps, "quotes and journey imported");
    } else {
        tracing::info!(quotes = report.quotes, "quotes imported, journey unchanged");
    }

    Ok(())
}
