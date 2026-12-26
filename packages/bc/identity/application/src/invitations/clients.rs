//! The people of a client: an account each, and a link by email into the
//! client space. Which organisation they belong to, and who may invite
//! into it, is the client context's to decide.

use chrono::Utc;
use identity_domain::access::{AccessRepository, LinkPurpose, LoginLink};
use identity_domain::value_objects::{AccountId, Email, PersonName};
use identity_domain::{Account, AccountRepository, InvitationRepository};
use sk_kernel::{AccessDenied, Actor, CommandHandler, Grant, Language};
use uuid::Uuid;

use super::InvitationCommandHandler;
use crate::IdentityError;
use crate::ports::{ClientInvitationMessage, LinkSender};

/// The owner invites clients, and clients their colleagues.
fn may_invite(actor: &Actor) -> Result<AccountId, AccessDenied> {
    actor
        .require(Grant::Owner)
        .or_else(|_| actor.require(Grant::Client))
        .map(AccountId::from_uuid)
}

/// Opens an account for someone who follows a project. Someone already
/// known keeps theirs, with its name and language.
#[derive(Debug, Clone)]
pub struct OpenClientAccount {
    pub actor: Actor,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub language: Language,
}

impl<A, X, I, L> CommandHandler<OpenClientAccount> for InvitationCommandHandler<A, X, I, L>
where
    A: AccountRepository,
    X: AccessRepository,
    I: InvitationRepository,
    L: LinkSender,
{
    type Output = Uuid;
    type Error = IdentityError;

    async fn handle(&self, command: OpenClientAccount) -> Result<Uuid, IdentityError> {
        may_invite(&command.actor)?;
        let name = PersonName::new(&command.first_name, &command.last_name)?;
        let email = Email::parse(&command.email)?;

        let account = match self.accounts.find_by_email(&email).await? {
            Some(account) if account.is_owner() => return Err(IdentityError::OwnerInvited),
            Some(mut account) => {
                if account.grant(Grant::Client) {
                    self.accounts.add_grant(account.id(), Grant::Client).await?;
                }

                account
            }
            None => {
                let account = Account::register_client(name, email, command.language);
                self.accounts.insert(&account).await?;
                account
            }
        };

        Ok(*account.id().as_uuid())
    }
}

/// Emails a client the link into the space of their organisation.
#[derive(Debug, Clone)]
pub struct InviteClient {
    pub actor: Actor,
    pub account: Uuid,
    pub organisation: String,
}

impl<A, X, I, L> CommandHandler<InviteClient> for InvitationCommandHandler<A, X, I, L>
where
    A: AccountRepository,
    X: AccessRepository,
    I: InvitationRepository,
    L: LinkSender,
{
    type Output = ();
    type Error = IdentityError;

    async fn handle(&self, command: InviteClient) -> Result<(), IdentityError> {
        let inviter = may_invite(&command.actor)?;
        let client = self
            .accounts
            .find(AccountId::from_uuid(command.account))
            .await?
            .filter(|account| account.holds(Grant::Client))
            .ok_or(IdentityError::UnknownInvitation)?;
        let owner = self
            .accounts
            .find_owner()
            .await?
            .ok_or(IdentityError::NoOwner)?;
        let inviter = self
            .accounts
            .find(inviter)
            .await?
            .ok_or(IdentityError::NoSession)?;
        let (secret, link) =
            LoginLink::issue(client.id(), LinkPurpose::ClientInvitation, Utc::now());
        self.access.insert_login_link(&link).await?;
        self.sender
            .send_client_invitation(&ClientInvitationMessage {
                to: client.profile().email.to_string(),
                name: client.profile().name.first_name().to_owned(),
                inviter: full_name(&inviter),
                owner: full_name(&owner),
                organisation: command.organisation,
                secret: secret.expose().to_owned(),
                language: client.language(),
                link_valid_for_days: LinkPurpose::ClientInvitation.lifetime().num_days(),
            })
            .await?;
        Ok(())
    }
}

fn full_name(account: &Account) -> String {
    let name = &account.profile().name;
    format!("{} {}", name.first_name(), name.last_name())
}
