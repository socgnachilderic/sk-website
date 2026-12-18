//! Who may read a presentation as it was sent: the identity context's
//! invitations, reached by the resume context through the
//! [`ReaderAccessCheck`] port it declares.

use std::sync::Arc;

use identity_application::invitations::{
    CheckInvitation, InvitationAccess, InvitationQueryHandler,
};
use identity_infrastructure::postgres::{
    PgAccessRepository, PgAccountRepository, PgInvitationRepository,
};
use resume_application::sent::{ReaderAccess, ReaderAccessCheck};
use resume_domain::SnapshotId;
use sk_kernel::{QueryHandler, RepositoryError};

type Invitations =
    InvitationQueryHandler<PgAccountRepository, PgAccessRepository, PgInvitationRepository>;

/// [`ReaderAccessCheck`] over the owner's invitations.
#[derive(Debug, Clone)]
pub(crate) struct InvitedReaders {
    invitations: Arc<Invitations>,
}

impl InvitedReaders {
    pub(crate) fn new(invitations: Arc<Invitations>) -> Self {
        Self { invitations }
    }
}

impl ReaderAccessCheck for InvitedReaders {
    async fn access(
        &self,
        account: uuid::Uuid,
        snapshot: SnapshotId,
    ) -> Result<ReaderAccess, RepositoryError> {
        let access = self
            .invitations
            .handle(CheckInvitation {
                account,
                resource: snapshot.as_uuid(),
            })
            .await
            .map_err(RepositoryError::storage)?;
        Ok(match access {
            InvitationAccess::Granted => ReaderAccess::Granted,
            InvitationAccess::Expired => ReaderAccess::Expired,
            InvitationAccess::Revoked => ReaderAccess::Revoked,
            InvitationAccess::None => ReaderAccess::None,
        })
    }
}
