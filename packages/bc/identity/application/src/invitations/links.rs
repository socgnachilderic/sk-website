use chrono::{TimeDelta, Utc};
use identity_domain::access::{AccessRepository, LinkPurpose, LoginLink, LoginLinkError, Secret};
use identity_domain::value_objects::Email;
use identity_domain::{Account, AccountRepository, InvitationRepository};
use sk_kernel::{CommandHandler, Grant, QueryHandler};

use super::{InvitationCommandHandler, InvitationQueryHandler, LinkPreview, OpenedLink};
use crate::IdentityError;
use crate::commands::open_session;
use crate::ports::{LinkSender, SignInLinkMessage};

/// How many sign-in links an address may ask for in an hour.
pub(crate) const LINKS_PER_HOUR: usize = 3;

/// Whether a link signs its holder in: all do but the owner's first, which
/// registers a passkey.
fn signs_in(purpose: LinkPurpose) -> bool {
    purpose != LinkPurpose::EnrolPasskey
}

/// What a sign-in or invitation link would do, without using it.
#[derive(Debug, Clone)]
pub struct PreviewLink {
    pub link: Secret,
}

impl<A, X, I> QueryHandler<PreviewLink> for InvitationQueryHandler<A, X, I>
where
    A: AccountRepository,
    X: AccessRepository,
    I: InvitationRepository,
{
    type Output = LinkPreview;
    type Error = IdentityError;

    async fn handle(&self, query: PreviewLink) -> Result<LinkPreview, IdentityError> {
        let link = self
            .access
            .find_login_link(query.link.hash())
            .await?
            .filter(|link| signs_in(link.purpose()))
            .ok_or(IdentityError::UnknownLink)?;
        link.check(Utc::now())?;
        let account = self
            .accounts
            .find(link.account())
            .await?
            .ok_or(IdentityError::UnknownLink)?;
        Ok(LinkPreview {
            purpose: link.purpose(),
            first_name: account.profile().name.first_name().to_owned(),
            language: account.language(),
            target: link.target(),
        })
    }
}

/// Uses a sign-in or invitation link: it signs its account in, once, and
/// an invitation is marked opened.
#[derive(Debug, Clone)]
pub struct OpenLink {
    pub link: Secret,
}

impl<A, X, I, L> CommandHandler<OpenLink> for InvitationCommandHandler<A, X, I, L>
where
    A: AccountRepository,
    X: AccessRepository,
    I: InvitationRepository,
    L: LinkSender,
{
    type Output = OpenedLink;
    type Error = IdentityError;

    async fn handle(&self, command: OpenLink) -> Result<OpenedLink, IdentityError> {
        let hash = command.link.hash();
        let link = self
            .access
            .find_login_link(hash)
            .await?
            .filter(|link| signs_in(link.purpose()))
            .ok_or(IdentityError::UnknownLink)?;
        let now = Utc::now();
        link.check(now)?;

        if !self.access.use_login_link(hash, now).await? {
            return Err(LoginLinkError::Used.into());
        }

        let account = self
            .accounts
            .find(link.account())
            .await?
            .ok_or(IdentityError::UnknownLink)?;

        if let (LinkPurpose::Invitation, Some(resource)) = (link.purpose(), link.target()) {
            for mut invitation in self
                .invitations
                .of_account_to(account.id(), resource)
                .await?
            {
                invitation.open(now);
                self.invitations.save(&invitation).await?;
            }
        }

        Ok(OpenedLink {
            session: open_session(self.access.as_ref(), account.id()).await?,
            language: account.language(),
            purpose: link.purpose(),
            target: link.target(),
        })
    }
}

/// Emails a sign-in link to a recruiter, or a client, who asks for one. The answer is the
/// same whether the address is known or not, and past a few links an hour
/// nothing more is sent. The owner signs in otherwise.
#[derive(Debug, Clone)]
pub struct SendSignInLink {
    pub email: String,
    /// Whether it leads back to the client space.
    pub to_client_space: bool,
}

impl<A, X, I, L> CommandHandler<SendSignInLink> for InvitationCommandHandler<A, X, I, L>
where
    A: AccountRepository,
    X: AccessRepository,
    I: InvitationRepository,
    L: LinkSender,
{
    type Output = ();
    type Error = IdentityError;

    async fn handle(&self, command: SendSignInLink) -> Result<(), IdentityError> {
        let email = Email::parse(&command.email)?;

        let Some(account) = self.accounts.find_by_email(&email).await? else {
            return Ok(());
        };

        if account.is_owner() {
            return Ok(());
        }

        // A client's link is for a client: who is not one gets nothing, and
        // is not told.
        if command.to_client_space && !account.holds(Grant::Client) {
            return Ok(());
        }

        let purpose = if command.to_client_space {
            LinkPurpose::ClientSignIn
        } else {
            LinkPurpose::SignIn
        };

        mail_sign_in_link(
            self.access.as_ref(),
            self.sender.as_ref(),
            &account,
            purpose,
        )
        .await
    }
}

/// Emails `account` a link that signs it in, unless it was sent a few
/// within the hour.
pub(crate) async fn mail_sign_in_link<X: AccessRepository, L: LinkSender>(
    access: &X,
    sender: &L,
    account: &Account,
    purpose: LinkPurpose,
) -> Result<(), IdentityError> {
    let now = Utc::now();
    let mut recent = 0;

    for purpose in [LinkPurpose::SignIn, LinkPurpose::ClientSignIn] {
        recent += access
            .count_login_links(account.id(), purpose, now - TimeDelta::hours(1))
            .await?;
    }

    if recent >= LINKS_PER_HOUR {
        tracing::warn!("sign-in links asked for too often: none sent");
        return Ok(());
    }

    let (secret, link) = LoginLink::issue(account.id(), purpose, now);
    access.insert_login_link(&link).await?;
    sender
        .send_sign_in_link(&SignInLinkMessage {
            to: account.profile().email.to_string(),
            name: account.profile().name.first_name().to_owned(),
            secret: secret.expose().to_owned(),
            language: account.language(),
            valid_for_minutes: purpose.lifetime().num_minutes(),
        })
        .await?;
    Ok(())
}
