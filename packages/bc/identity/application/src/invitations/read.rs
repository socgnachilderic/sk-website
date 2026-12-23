use chrono::Utc;
use identity_domain::access::AccessRepository;
use identity_domain::invitation::InvitationState;
use identity_domain::value_objects::AccountId;
use identity_domain::{AccountRepository, InvitationRepository};
use sk_kernel::{Actor, Grant, QueryHandler};
use uuid::Uuid;

use super::{InvitationAccess, InvitationDto, InvitationQueryHandler, RecruiterInvitationDto};
use crate::IdentityError;

/// The owner's invitations, the latest first: all of them, or those to
/// some resources only.
#[derive(Debug, Clone)]
pub struct ListInvitations {
    pub actor: Actor,
    pub resources: Option<Vec<Uuid>>,
}

impl<A, X, I> QueryHandler<ListInvitations> for InvitationQueryHandler<A, X, I>
where
    A: AccountRepository,
    X: AccessRepository,
    I: InvitationRepository,
{
    type Output = Vec<InvitationDto>;
    type Error = IdentityError;

    async fn handle(&self, query: ListInvitations) -> Result<Vec<InvitationDto>, IdentityError> {
        query.actor.require(Grant::Owner)?;
        let now = Utc::now();
        let mut listed = Vec::new();

        for invitation in self.invitations.all().await? {
            if query
                .resources
                .as_ref()
                .is_some_and(|resources| !resources.contains(&invitation.resource()))
            {
                continue;
            }

            if let Some(recruiter) = self.accounts.find(invitation.account()).await? {
                listed.push(InvitationDto::new(&invitation, &recruiter, now));
            }
        }

        Ok(listed)
    }
}

/// What the account signed in was invited to, the latest first.
#[derive(Debug, Clone)]
pub struct MyInvitations {
    pub actor: Actor,
}

impl<A, X, I> QueryHandler<MyInvitations> for InvitationQueryHandler<A, X, I>
where
    A: AccountRepository,
    X: AccessRepository,
    I: InvitationRepository,
{
    type Output = Vec<RecruiterInvitationDto>;
    type Error = IdentityError;

    async fn handle(
        &self,
        query: MyInvitations,
    ) -> Result<Vec<RecruiterInvitationDto>, IdentityError> {
        let account = AccountId::from_uuid(query.actor.signed_in()?);
        let now = Utc::now();
        Ok(self
            .invitations
            .of_account(account)
            .await?
            .iter()
            .map(|invitation| RecruiterInvitationDto {
                resource: invitation.resource(),
                label: invitation.label().to_owned(),
                expires_at: invitation.expires_at(),
                state: invitation.state(now).code(),
            })
            .collect())
    }
}

/// Whether an account may read a resource: granted while one of its
/// invitations to it lasts, else as its latest invitation stands.
#[derive(Debug, Clone, Copy)]
pub struct CheckInvitation {
    pub account: Uuid,
    pub resource: Uuid,
}

impl<A, X, I> QueryHandler<CheckInvitation> for InvitationQueryHandler<A, X, I>
where
    A: AccountRepository,
    X: AccessRepository,
    I: InvitationRepository,
{
    type Output = InvitationAccess;
    type Error = IdentityError;

    async fn handle(&self, query: CheckInvitation) -> Result<InvitationAccess, IdentityError> {
        let now = Utc::now();
        let states: Vec<InvitationState> = self
            .invitations
            .of_account_to(AccountId::from_uuid(query.account), query.resource)
            .await?
            .iter()
            .map(|invitation| invitation.state(now))
            .collect();
        Ok(if states.iter().any(|state| state.grants_access()) {
            InvitationAccess::Granted
        } else {
            match states.first() {
                Some(InvitationState::Revoked) => InvitationAccess::Revoked,
                Some(_) => InvitationAccess::Expired,
                None => InvitationAccess::None,
            }
        })
    }
}
