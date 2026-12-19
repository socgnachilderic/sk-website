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

/// Why a sent presentation could not be typeset.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the presentation could not be typeset: {0}")]
pub struct TypesetError(pub String);

/// Writes a sent presentation as a PDF; the layout and the type belong to
/// the adapter.
pub trait PresentationTypesetter: Send + Sync {
    fn typeset(
        &self,
        presentation: super::SentPresentationDto,
    ) -> impl Future<Output = Result<Vec<u8>, TypesetError>> + Send;
}
