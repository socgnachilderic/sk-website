//! `import-resume` command: imports the owner's profile and catalogue.

use std::path::Path;
use std::sync::Arc;

use resume_application::catalogue::ImportCatalogueHandler;
use resume_infrastructure::postgres::PgCatalogueRepository;
use sk_kernel::CommandHandler;
use sqlx::PgPool;

use crate::edited::may_import;
use crate::resume_file::ResumeFile;

pub(crate) async fn run(pool: PgPool, path: &Path, replace: bool) -> anyhow::Result<()> {
    if !may_import(
        &pool,
        &["profile", "catalogue_item", "skill_group"],
        replace,
    )
    .await?
    {
        return Ok(());
    }

    let command = ResumeFile::read(path)?.into_command()?;
    let report = ImportCatalogueHandler::new(Arc::new(PgCatalogueRepository::new(pool)))
        .handle(command)
        .await?;
    tracing::info!(
        profile = report.profile,
        skill_groups = report.skill_groups,
        items = report.items,
        "résumé imported"
    );
    Ok(())
}
