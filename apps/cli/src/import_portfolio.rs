//! `import-portfolio` command: imports the technologies and case studies of
//! a content folder.

use std::path::Path;
use std::sync::Arc;

use portfolio_application::commands::ImportPortfolioHandler;
use portfolio_infrastructure::postgres::PgPortfolioRepository;
use sk_kernel::CommandHandler;
use sqlx::PgPool;

use crate::portfolio_files::read_portfolio;

pub(crate) async fn run(
    pool: PgPool,
    folder: &Path,
    replace_rewritten: bool,
) -> anyhow::Result<()> {
    let mut command = read_portfolio(folder)?;
    command.replace_rewritten = replace_rewritten;
    let report = ImportPortfolioHandler::new(Arc::new(PgPortfolioRepository::new(pool)))
        .handle(command)
        .await?;
    tracing::info!(
        technologies = report.technologies,
        case_studies = report.case_studies,
        drafts = report.drafts,
        "portfolio imported"
    );

    for (slug, language) in &report.kept {
        tracing::warn!(
            case_study = %slug,
            language = language.code(),
            "text rewritten in the workshop kept; pass --replace-rewritten to replace it"
        );
    }

    Ok(())
}
