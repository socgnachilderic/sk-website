use chrono::{DateTime, Utc};
use identity_domain::access::AccessRepository;
use identity_domain::{AccountRepository, InvitationRepository};
use sk_kernel::{Actor, CommandHandler, Grant};

use super::InvitationCommandHandler;
use crate::IdentityError;
use crate::ports::LinkSender;

/// The owner cuts an access off, at once.
#[derive(Debug, Clone)]
pub struct RevokeInvitation {
    pub actor: Actor,
    pub id: String,
}

impl<A, X, I, L> CommandHandler<RevokeInvitation> for InvitationCommandHandler<A, X, I, L>
where
    A: AccountRepository,
    X: AccessRepository,
    I: InvitationRepository,
    L: LinkSender,
{
    type Output = ();
    type Error = IdentityError;

    async fn handle(&self, command: RevokeInvitation) -> Result<(), IdentityError> {
        command.actor.require(Grant::Owner)?;
        let mut invitation = self.invitation(&command.id).await?;
        invitation.revoke(Utc::now());
        Ok(self.invitations.save(&invitation).await?)
    }
}

/// The owner gives an access until a new end, even after cutting it off.
#[derive(Debug, Clone)]
pub struct ExtendInvitation {
    pub actor: Actor,
    pub id: String,
    pub until: DateTime<Utc>,
}

impl<A, X, I, L> CommandHandler<ExtendInvitation> for InvitationCommandHandler<A, X, I, L>
where
    A: AccountRepository,
    X: AccessRepository,
    I: InvitationRepository,
    L: LinkSender,
{
    type Output = ();
    type Error = IdentityError;

    async fn handle(&self, command: ExtendInvitation) -> Result<(), IdentityError> {
        command.actor.require(Grant::Owner)?;
        let mut invitation = self.invitation(&command.id).await?;
        invitation.extend(command.until, Utc::now())?;
        Ok(self.invitations.save(&invitation).await?)
    }
}
