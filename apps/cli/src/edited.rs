//! What the owner changed from the workshop is not lost to a file: an
//! import leaves alone the content its journal says was edited there.

use std::sync::Arc;

use sk_audit::PgAuditTrail;
use sk_kernel::{AuditTrail, JournalQuery};
use sqlx::PgPool;

/// Whether an import of these kinds of things may go on: they were never
/// edited in the workshop, or `replace` says to replace them anyway. Says
/// so when it may not.
pub(crate) async fn may_import(
    pool: &PgPool,
    kinds: &[&str],
    replace: bool,
) -> anyhow::Result<bool> {
    if replace {
        return Ok(true);
    }

    let trail = Arc::new(PgAuditTrail::new(pool.clone()));

    for kind in kinds {
        let query = JournalQuery {
            kind: Some((*kind).to_owned()),
            ..JournalQuery::default()
        };

        if trail.entries(query).await?.entries.total > 0 {
            tracing::warn!(
                kind,
                "left as edited in the workshop: import with --replace-edited to replace it"
            );
            return Ok(false);
        }
    }

    Ok(true)
}
