//! `passkey-link` command: prints the link that registers a passkey on the
//! owner's account. The owner signs in with passkeys only, so this is how the
//! first one is registered, and how access comes back if every device and
//! every recovery code is lost.

use std::io::Write;
use std::sync::Arc;

use identity_application::IdentityError;
use identity_application::commands::{IssueEnrolmentLink, IssueEnrolmentLinkHandler};
use identity_infrastructure::postgres::{PgAccessRepository, PgAccountRepository};
use sk_kernel::CommandHandler;
use sqlx::PgPool;

pub(crate) async fn run(pool: PgPool, site_url: &str) -> anyhow::Result<()> {
    let handler = IssueEnrolmentLinkHandler::new(
        Arc::new(PgAccountRepository::new(pool.clone())),
        Arc::new(PgAccessRepository::new(pool)),
    );
    let link = handler
        .handle(IssueEnrolmentLink)
        .await
        .map_err(|error| match error {
            IdentityError::NoOwner => anyhow::anyhow!("no owner yet: run `sk-cli seed` first"),
            other => anyhow::Error::new(other),
        })?;
    let url = format!(
        "{}/admin/auth/link/{}",
        site_url.trim_end_matches('/'),
        link.secret
    );
    // The link is the output: printed alone, not logged.
    writeln!(std::io::stdout().lock(), "{url}")?;
    tracing::info!(expires_at = %link.expires_at, "passkey link issued, valid once");
    Ok(())
}
