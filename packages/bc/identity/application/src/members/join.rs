use std::sync::Arc;

use chrono::{DateTime, TimeDelta, Utc};
use identity_domain::access::{
    AccessRepository, LinkPurpose, LoginLinkError, Secret, SignUp, SignUpRepository,
};
use identity_domain::value_objects::{Email, PersonName};
use identity_domain::{Account, AccountRepository};
use sk_kernel::{CommandHandler, Language, QueryHandler};

use crate::commands::open_session;
use crate::invitations::{LINKS_PER_HOUR, mail_sign_in_link};
use crate::ports::{LinkSender, SignUpMessage, SocialAnswer, SocialProviders};
use crate::{IdentityError, IssuedSecret};

/// Becoming a member, over the accounts, what gives access to them, the
/// sign-ups in progress, the providers and the service that sends links.
#[derive(Debug)]
pub struct MembershipHandler<A, X, S, P, L> {
    accounts: Arc<A>,
    access: Arc<X>,
    sign_ups: Arc<S>,
    providers: Arc<P>,
    sender: Arc<L>,
}

impl<A, X, S, P, L> MembershipHandler<A, X, S, P, L> {
    pub fn new(
        accounts: Arc<A>,
        access: Arc<X>,
        sign_ups: Arc<S>,
        providers: Arc<P>,
        sender: Arc<L>,
    ) -> Self {
        Self {
            accounts,
            access,
            sign_ups,
            providers,
            sender,
        }
    }
}

/// Someone asks to become a member with an address: a link leaves for it,
/// to sign up with or, when it has an account already, to sign in. The
/// answer is the same in every case, and past a few links an hour nothing
/// more is sent.
#[derive(Debug, Clone)]
pub struct AskToJoin {
    pub email: String,
    pub language: Language,
}

impl<A, X, S, P, L> CommandHandler<AskToJoin> for MembershipHandler<A, X, S, P, L>
where
    A: AccountRepository,
    X: AccessRepository,
    S: SignUpRepository,
    P: SocialProviders,
    L: LinkSender,
{
    type Output = ();
    type Error = IdentityError;

    async fn handle(&self, command: AskToJoin) -> Result<(), IdentityError> {
        self.send_link(Email::parse(&command.email)?, command.language)
            .await
    }
}

impl<A, X, S, P, L> MembershipHandler<A, X, S, P, L>
where
    A: AccountRepository,
    X: AccessRepository,
    S: SignUpRepository,
    L: LinkSender,
{
    /// Sends an address the link that proves it: to sign in when it has an
    /// account, to sign up when it has none.
    async fn send_link(&self, email: Email, language: Language) -> Result<(), IdentityError> {
        if let Some(account) = self.accounts.find_by_email(&email).await? {
            // The owner has their own way in.
            if account.is_owner() {
                return Ok(());
            }

            return mail_sign_in_link(
                self.access.as_ref(),
                self.sender.as_ref(),
                &account,
                LinkPurpose::SignIn,
            )
            .await;
        }

        let now = Utc::now();

        if self
            .sign_ups
            .count(&email, now - TimeDelta::hours(1))
            .await?
            >= LINKS_PER_HOUR
        {
            tracing::warn!("sign-up links asked for too often: none sent");
            return Ok(());
        }

        let (secret, sign_up) = SignUp::open(email, language, now);
        self.sign_ups.insert(&sign_up).await?;
        self.sender
            .send_sign_up_link(&SignUpMessage {
                to: sign_up.email.to_string(),
                secret: secret.expose().to_owned(),
                language: sign_up.language,
                valid_for_minutes: SignUp::LIFETIME.num_minutes(),
            })
            .await?;
        Ok(())
    }
}

/// What a sign-up in progress already knows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignUpPreview {
    pub email: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub language: Language,
}

/// Looks at a sign-up without finishing it: a mail scanner that follows its
/// link creates nothing.
#[derive(Debug, Clone)]
pub struct PreviewSignUp {
    pub link: Secret,
}

impl<A, X, S, P, L> QueryHandler<PreviewSignUp> for MembershipHandler<A, X, S, P, L>
where
    A: AccountRepository,
    X: AccessRepository,
    S: SignUpRepository,
    P: SocialProviders,
    L: LinkSender,
{
    type Output = SignUpPreview;
    type Error = IdentityError;

    async fn handle(&self, query: PreviewSignUp) -> Result<SignUpPreview, IdentityError> {
        let sign_up = self
            .sign_ups
            .find(query.link.hash())
            .await?
            .ok_or(IdentityError::UnknownLink)?;
        sign_up.check(Utc::now())?;
        Ok(SignUpPreview {
            email: sign_up.email.to_string(),
            first_name: sign_up.first_name,
            last_name: sign_up.last_name,
            language: sign_up.language,
        })
    }
}

/// Finishes a sign-up: the account is created with the name given, and
/// signed in. An address that got an account meanwhile keeps that one.
#[derive(Debug, Clone)]
pub struct Join {
    pub link: Secret,
    pub first_name: String,
    pub last_name: String,
    /// The language of the page: the account's from now on.
    pub language: Language,
}

impl<A, X, S, P, L> CommandHandler<Join> for MembershipHandler<A, X, S, P, L>
where
    A: AccountRepository,
    X: AccessRepository,
    S: SignUpRepository,
    P: SocialProviders,
    L: LinkSender,
{
    type Output = IssuedSecret;
    type Error = IdentityError;

    async fn handle(&self, command: Join) -> Result<IssuedSecret, IdentityError> {
        let name = PersonName::new(&command.first_name, &command.last_name)?;
        let hash = command.link.hash();
        let sign_up = self
            .sign_ups
            .find(hash)
            .await?
            .ok_or(IdentityError::UnknownLink)?;
        let now = Utc::now();
        sign_up.check(now)?;

        if !self.sign_ups.finish(hash, now).await? {
            return Err(LoginLinkError::Used.into());
        }

        let account = match self.accounts.find_by_email(&sign_up.email).await? {
            Some(account) if account.is_owner() => return Err(IdentityError::NotForOwner),
            Some(account) => account,
            None => {
                let account = Account::register_member(name, sign_up.email, command.language);
                self.accounts.insert(&account).await?;
                account
            }
        };

        if let Some(user) = sign_up.provider {
            let link = user.linked_to(account.id())?;
            self.access.save_provider_link(&link, now).await?;
        }

        open_session(self.access.as_ref(), account.id()).await
    }
}

/// The identity provider sent someone back, signed in there with an account
/// they hold elsewhere.
#[derive(Debug, Clone)]
pub struct EnterWithProvider {
    pub answer: SocialAnswer,
    /// What this browser left with.
    pub proof: Secret,
    pub language: Language,
}

/// Where someone recognised by a provider stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entered {
    /// They had an account: its session.
    SignedIn {
        session: IssuedSecret,
        language: Language,
    },
    /// They are new: the secret of the sign-up to finish.
    SigningUp(IssuedSecret),
    /// The provider does not know whether the address is theirs: a link left
    /// for it.
    LinkSent,
}

impl<A, X, S, P, L> CommandHandler<EnterWithProvider> for MembershipHandler<A, X, S, P, L>
where
    A: AccountRepository,
    X: AccessRepository,
    S: SignUpRepository,
    P: SocialProviders,
    L: LinkSender,
{
    type Output = Entered;
    type Error = IdentityError;

    async fn handle(&self, command: EnterWithProvider) -> Result<Entered, IdentityError> {
        let known = self
            .providers
            .identify(&command.answer, &command.proof)
            .await?;
        let now = Utc::now();
        let email = Email::parse(&known.email)?;

        // The provider's own identifier first: an address may change there.
        let linked = match self
            .access
            .account_linked_to(&known.user.provider, &known.user.subject)
            .await?
        {
            Some(id) => self.accounts.find(id).await?,
            None => None,
        };

        let account = match linked {
            Some(account) => Some(account),
            // An address only claimed opens nothing, and nothing is linked
            // to it: whoever reads its mail enters by the link.
            None if !known.email_verified => {
                self.send_link(email, command.language).await?;
                return Ok(Entered::LinkSent);
            }
            None => self.accounts.find_by_email(&email).await?,
        };

        let Some(account) = account else {
            let (secret, sign_up) = SignUp::open(email, command.language, now);
            let sign_up = SignUp {
                first_name: known.first_name,
                last_name: known.last_name,
                provider: Some(known.user),
                ..sign_up
            };
            self.sign_ups.insert(&sign_up).await?;
            return Ok(Entered::SigningUp(IssuedSecret {
                secret: secret.expose().to_owned(),
                expires_at: sign_up.expires_at,
            }));
        };

        // The site's keys are not entrusted to another site.
        if account.is_owner() {
            return Err(IdentityError::NotForOwner);
        }

        let link = known.user.linked_to(account.id())?;
        self.access.save_provider_link(&link, now).await?;
        Ok(Entered::SignedIn {
            session: open_session(self.access.as_ref(), account.id()).await?,
            language: account.language(),
        })
    }
}

/// Erases the sign-ups nobody finished: the address goes with them.
#[derive(Debug, Clone, Copy)]
pub struct EraseOldSignUps {
    pub now: DateTime<Utc>,
}

impl<A, X, S, P, L> CommandHandler<EraseOldSignUps> for MembershipHandler<A, X, S, P, L>
where
    A: AccountRepository,
    X: AccessRepository,
    S: SignUpRepository,
    P: SocialProviders,
    L: LinkSender,
{
    type Output = u64;
    type Error = IdentityError;

    async fn handle(&self, command: EraseOldSignUps) -> Result<u64, IdentityError> {
        // Kept an hour more: the limit per hour counts them.
        Ok(self
            .sign_ups
            .erase_expired(command.now - TimeDelta::hours(1))
            .await?)
    }
}
