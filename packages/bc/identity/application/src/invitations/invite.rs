use chrono::{DateTime, Utc};
use identity_domain::access::{AccessRepository, LinkPurpose, LoginLink};
use identity_domain::invitation::{Invitation, InvitationId};
use identity_domain::value_objects::{Email, PersonName};
use identity_domain::{Account, AccountRepository, InvitationRepository};
use sk_kernel::{Actor, CommandHandler, Grant, Language};
use uuid::Uuid;

use super::{InvitationCommandHandler, InvitationDto};
use crate::IdentityError;
use crate::ports::{InvitationMessage, LinkSender};

/// The owner invites a recruiter, by name and email, to read `resource`
/// (a presentation as it was sent, named `label`) until `access_until`,
/// sixty days by default. Someone already known keeps their account.
#[derive(Debug, Clone)]
pub struct InviteRecruiter {
    pub actor: Actor,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub company: Option<String>,
    /// The language a new recruiter is spoken to in.
    pub language: Language,
    pub resource: Uuid,
    pub label: String,
    pub access_until: Option<DateTime<Utc>>,
}

impl<A, X, I, L> CommandHandler<InviteRecruiter> for InvitationCommandHandler<A, X, I, L>
where
    A: AccountRepository,
    X: AccessRepository,
    I: InvitationRepository,
    L: LinkSender,
{
    type Output = InvitationDto;
    type Error = IdentityError;

    async fn handle(&self, command: InviteRecruiter) -> Result<InvitationDto, IdentityError> {
        command.actor.require(Grant::Owner)?;
        let name = PersonName::new(&command.first_name, &command.last_name)?;
        let email = Email::parse(&command.email)?;
        let now = Utc::now();

        let recruiter = match self.accounts.find_by_email(&email).await? {
            Some(account) if account.is_owner() => return Err(IdentityError::OwnerInvited),
            Some(mut account) => {
                if account.grant(Grant::Recruiter) {
                    self.accounts
                        .add_grant(account.id(), Grant::Recruiter)
                        .await?;
                }

                account
            }
            None => {
                let account = Account::register_recruiter(name, email, command.language);
                self.accounts.insert(&account).await?;
                account
            }
        };

        let invitation = Invitation::send(
            recruiter.id(),
            command.resource,
            &command.label,
            command.company.as_deref(),
            command
                .access_until
                .unwrap_or(now + Invitation::DEFAULT_ACCESS),
            now,
        )?;
        self.invitations.save(&invitation).await?;
        self.send(&invitation, &recruiter, now).await?;
        Ok(InvitationDto::new(&invitation, &recruiter, now))
    }
}

/// Sends an invitation again, with a new link: the first email was lost,
/// or its link waited too long.
#[derive(Debug, Clone)]
pub struct ResendInvitation {
    pub actor: Actor,
    pub id: String,
}

impl<A, X, I, L> CommandHandler<ResendInvitation> for InvitationCommandHandler<A, X, I, L>
where
    A: AccountRepository,
    X: AccessRepository,
    I: InvitationRepository,
    L: LinkSender,
{
    type Output = ();
    type Error = IdentityError;

    async fn handle(&self, command: ResendInvitation) -> Result<(), IdentityError> {
        command.actor.require(Grant::Owner)?;
        let invitation = self.invitation(&command.id).await?;
        let recruiter = self
            .accounts
            .find(invitation.account())
            .await?
            .ok_or(IdentityError::UnknownInvitation)?;
        self.send(&invitation, &recruiter, Utc::now()).await
    }
}

impl<A, X, I, L> InvitationCommandHandler<A, X, I, L>
where
    A: AccountRepository,
    X: AccessRepository,
    I: InvitationRepository,
    L: LinkSender,
{
    pub(super) async fn invitation(&self, id: &str) -> Result<Invitation, IdentityError> {
        let id: InvitationId = id.parse().map_err(|_| IdentityError::UnknownInvitation)?;
        self.invitations
            .find(id)
            .await?
            .ok_or(IdentityError::UnknownInvitation)
    }

    /// Issues the link that opens the invitation, and emails it.
    async fn send(
        &self,
        invitation: &Invitation,
        recruiter: &Account,
        now: DateTime<Utc>,
    ) -> Result<(), IdentityError> {
        let owner = self
            .accounts
            .find_owner()
            .await?
            .ok_or(IdentityError::NoOwner)?;
        let (secret, link) = LoginLink::issue_to(
            recruiter.id(),
            LinkPurpose::Invitation,
            Some(invitation.resource()),
            now,
        );
        self.access.insert_login_link(&link).await?;
        let owner = &owner.profile().name;
        self.sender
            .send_invitation(&InvitationMessage {
                to: recruiter.profile().email.to_string(),
                recruiter: recruiter.profile().name.first_name().to_owned(),
                owner: format!("{} {}", owner.first_name(), owner.last_name()),
                label: invitation.label().to_owned(),
                secret: secret.expose().to_owned(),
                language: recruiter.language(),
                link_valid_for_days: LinkPurpose::Invitation.lifetime().num_days(),
                access_until: invitation.expires_at(),
            })
            .await?;
        Ok(())
    }
}
