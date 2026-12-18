use std::future::Future;

use resume_domain::SnapshotId;
use sk_kernel::RepositoryError;

/// What a reader may do with a sent presentation, as the context that
/// invites recruiters knows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReaderAccess {
    /// Invited, and the access lasts.
    Granted,
    /// Invited, but the access is over.
    Expired,
    /// Invited, then cut off by the owner.
    Revoked,
    /// Never invited to it.
    None,
}

/// Asks whether an account was invited to a sent presentation: the
/// invitations belong to the identity context, reached through this port.
pub trait ReaderAccessCheck: Send + Sync {
    fn access(
        &self,
        account: uuid::Uuid,
        snapshot: SnapshotId,
    ) -> impl Future<Output = Result<ReaderAccess, RepositoryError>> + Send;
}
