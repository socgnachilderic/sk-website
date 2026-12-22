//! `reindex` command: files again, in the search index, everything the
//! administration suggests: today the recruiters invited and their
//! companies, rebuilt from the invitations.

use std::sync::Arc;

use identity_application::directory::{DirectoryCommandHandler, RebuildDirectory};
use identity_infrastructure::postgres::{PgAccountRepository, PgInvitationRepository};
use sk_kernel::CommandHandler;
use sk_search::PgSearchIndex;
use sqlx::PgPool;

pub(crate) async fn run(pool: PgPool) -> anyhow::Result<()> {
    let rebuilt = DirectoryCommandHandler::new(
        Arc::new(PgAccountRepository::new(pool.clone())),
        Arc::new(PgInvitationRepository::new(pool.clone())),
        Arc::new(PgSearchIndex::new(pool)),
    )
    .handle(RebuildDirectory)
    .await?;
    tracing::info!(
        recruiters = rebuilt.recruiters,
        companies = rebuilt.companies,
        "search index rebuilt"
    );
    Ok(())
}
