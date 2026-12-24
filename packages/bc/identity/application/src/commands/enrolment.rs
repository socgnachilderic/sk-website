//! Registering a passkey: the owner's first one through a link issued from the
//! command line, the next ones from a signed-in session.

use std::sync::Arc;

use chrono::Utc;
use identity_domain::access::{
    AccessRepository, LinkPurpose, LoginLink, Passkey, PasskeyId, PasskeyName, RecoveryCode,
    RecoveryCodes, Secret, Session,
};
use identity_domain::value_objects::AccountId;
use identity_domain::{Account, AccountRepository};
use sk_kernel::CommandHandler;

use crate::ports::{CeremonyId, Challenge, PasskeyCeremony};
use crate::{Enrolment, IdentityError, IssuedSecret};

/// Who registers a passkey: the holder of a sign-in link, or of a session.
#[derive(Debug, Clone)]
pub enum EnrolmentAccess {
    Link(Secret),
    Session(Secret),
}

/// Issues the link that registers the owner's first passkey, valid for a
/// quarter of an hour and once.
#[derive(Debug, Clone, Copy, Default)]
pub struct IssueEnrolmentLink;

#[derive(Debug)]
pub struct IssueEnrolmentLinkHandler<A, X> {
    accounts: Arc<A>,
    access: Arc<X>,
}

impl<A, X> IssueEnrolmentLinkHandler<A, X> {
    pub fn new(accounts: Arc<A>, access: Arc<X>) -> Self {
        Self { accounts, access }
    }
}

impl<A: AccountRepository, X: AccessRepository> CommandHandler<IssueEnrolmentLink>
    for IssueEnrolmentLinkHandler<A, X>
{
    type Output = IssuedSecret;
    type Error = IdentityError;

    async fn handle(&self, _command: IssueEnrolmentLink) -> Result<IssuedSecret, IdentityError> {
        let owner = self
            .accounts
            .find_owner()
            .await?
            .ok_or(IdentityError::NoOwner)?;
        let (secret, link) = LoginLink::issue(owner.id(), LinkPurpose::EnrolPasskey, Utc::now());
        self.access.insert_login_link(&link).await?;
        Ok(IssuedSecret {
            secret: secret.expose().to_owned(),
            expires_at: link.expires_at(),
        })
    }
}

/// Starts registering a passkey: returns the challenge for the browser.
#[derive(Debug, Clone)]
pub struct StartPasskeyEnrolment {
    pub access: EnrolmentAccess,
}

/// Finishes registering a passkey with the browser's answer.
#[derive(Debug, Clone)]
pub struct FinishPasskeyEnrolment {
    pub access: EnrolmentAccess,
    pub ceremony: CeremonyId,
    pub response: String,
    pub name: String,
}

#[derive(Debug)]
pub struct PasskeyEnrolmentHandler<A, X, W> {
    accounts: Arc<A>,
    access: Arc<X>,
    ceremony: Arc<W>,
}

impl<A, X, W> PasskeyEnrolmentHandler<A, X, W> {
    pub fn new(accounts: Arc<A>, access: Arc<X>, ceremony: Arc<W>) -> Self {
        Self {
            accounts,
            access,
            ceremony,
        }
    }
}

impl<A: AccountRepository, X: AccessRepository, W: PasskeyCeremony>
    PasskeyEnrolmentHandler<A, X, W>
{
    /// The account behind a link or a session, if it still opens one.
    async fn account(&self, access: &EnrolmentAccess) -> Result<Account, IdentityError> {
        let now = Utc::now();

        let id = match access {
            EnrolmentAccess::Link(secret) => {
                let link = self
                    .access
                    .find_login_link(secret.hash())
                    .await?
                    .filter(|link| link.purpose() == LinkPurpose::EnrolPasskey)
                    .ok_or(IdentityError::UnknownLink)?;
                link.check(now)?;
                link.account()
            }
            EnrolmentAccess::Session(secret) => self
                .access
                .find_session(secret.hash())
                .await?
                .filter(|session| session.is_active(now))
                .ok_or(IdentityError::NoSession)?
                .account(),
        };

        self.find(id).await
    }

    async fn find(&self, id: AccountId) -> Result<Account, IdentityError> {
        // The link or session outlived its account: nothing to open.
        self.accounts
            .find(id)
            .await?
            .ok_or(IdentityError::NoSession)
    }
}

impl<A: AccountRepository, X: AccessRepository, W: PasskeyCeremony>
    CommandHandler<StartPasskeyEnrolment> for PasskeyEnrolmentHandler<A, X, W>
{
    type Output = Challenge;
    type Error = IdentityError;

    async fn handle(&self, command: StartPasskeyEnrolment) -> Result<Challenge, IdentityError> {
        let account = self.account(&command.access).await?;
        let existing = self.access.passkeys_of(account.id()).await?;
        Ok(self.ceremony.start_registration(&account, &existing)?)
    }
}

impl<A: AccountRepository, X: AccessRepository, W: PasskeyCeremony>
    CommandHandler<FinishPasskeyEnrolment> for PasskeyEnrolmentHandler<A, X, W>
{
    type Output = Enrolment;
    type Error = IdentityError;

    async fn handle(&self, command: FinishPasskeyEnrolment) -> Result<Enrolment, IdentityError> {
        let name = PasskeyName::new(&command.name)?;
        let account = self.account(&command.access).await?;
        let credential =
            self.ceremony
                .finish_registration(command.ceremony, account.id(), &command.response)?;
        let now = Utc::now();

        // A link opens one passkey only, even if its holder sends twice.
        if let EnrolmentAccess::Link(secret) = &command.access
            && !self.access.use_login_link(secret.hash(), now).await?
        {
            return Err(IdentityError::Link(
                identity_domain::access::LoginLinkError::Used,
            ));
        }

        self.access
            .insert_passkey(&Passkey {
                id: PasskeyId::generate(),
                account: account.id(),
                credential_id: credential.credential_id,
                name,
                credential: credential.credential,
                created_at: now,
                last_used_at: None,
            })
            .await?;

        let session = match command.access {
            EnrolmentAccess::Link(_) => {
                let (secret, session) = Session::open(account.id(), now);
                self.access.insert_session(&session).await?;
                Some(IssuedSecret {
                    secret: secret.expose().to_owned(),
                    expires_at: session.expires_at(),
                })
            }
            EnrolmentAccess::Session(_) => None,
        };

        let recovery_codes = if self.access.unused_recovery_codes(account.id()).await? == 0 {
            let codes = RecoveryCodes::generate();
            self.access
                .replace_recovery_codes(account.id(), &codes.hashes(), now)
                .await?;
            Some(codes.codes().iter().map(RecoveryCode::printed).collect())
        } else {
            None
        };

        Ok(Enrolment {
            session,
            recovery_codes,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{
        FakeCeremony, InMemoryAccessRepository, InMemoryAccountRepository, profile,
    };
    use identity_domain::access::LoginLinkError;

    struct World {
        accounts: Arc<InMemoryAccountRepository>,
        access: Arc<InMemoryAccessRepository>,
        enrolment: PasskeyEnrolmentHandler<
            InMemoryAccountRepository,
            InMemoryAccessRepository,
            FakeCeremony,
        >,
        links: IssueEnrolmentLinkHandler<InMemoryAccountRepository, InMemoryAccessRepository>,
    }

    fn world() -> World {
        let accounts = Arc::new(InMemoryAccountRepository::with(vec![
            Account::register_owner(profile("owner@example.com")),
        ]));
        let access = Arc::new(InMemoryAccessRepository::default());
        World {
            enrolment: PasskeyEnrolmentHandler::new(
                accounts.clone(),
                access.clone(),
                Arc::new(FakeCeremony),
            ),
            links: IssueEnrolmentLinkHandler::new(accounts.clone(), access.clone()),
            accounts,
            access,
        }
    }

    async fn enrol(world: &World, access: EnrolmentAccess) -> Result<Enrolment, IdentityError> {
        let challenge = world
            .enrolment
            .handle(StartPasskeyEnrolment {
                access: access.clone(),
            })
            .await?;
        world
            .enrolment
            .handle(FinishPasskeyEnrolment {
                access,
                ceremony: challenge.ceremony,
                response: FakeCeremony::VALID.to_owned(),
                name: "Phone".to_owned(),
            })
            .await
    }

    async fn link(world: &World) -> Secret {
        let issued = world
            .links
            .handle(IssueEnrolmentLink)
            .await
            .expect("the owner exists");
        Secret::parse(&issued.secret).expect("a valid secret")
    }

    #[tokio::test]
    async fn the_link_registers_a_passkey_signs_in_and_prints_codes() {
        let world = world();
        let secret = link(&world).await;

        let enrolment = enrol(&world, EnrolmentAccess::Link(secret))
            .await
            .expect("enrolment succeeds");

        let owner = world.accounts.owner();
        assert_eq!(world.access.passkeys(owner).len(), 1);
        assert!(enrolment.session.is_some());
        assert_eq!(enrolment.recovery_codes.map(|codes| codes.len()), Some(10));
    }

    #[tokio::test]
    async fn a_link_serves_once() {
        let world = world();
        let secret = link(&world).await;
        enrol(&world, EnrolmentAccess::Link(secret.clone()))
            .await
            .expect("first use succeeds");

        let second = enrol(&world, EnrolmentAccess::Link(secret)).await;

        assert!(matches!(
            second,
            Err(IdentityError::Link(LoginLinkError::Used))
        ));
        assert_eq!(world.access.passkeys(world.accounts.owner()).len(), 1);
    }

    #[tokio::test]
    async fn an_unknown_link_or_session_registers_nothing() {
        let world = world();

        let by_link = enrol(&world, EnrolmentAccess::Link(Secret::generate())).await;
        let by_session = enrol(&world, EnrolmentAccess::Session(Secret::generate())).await;

        assert!(matches!(by_link, Err(IdentityError::UnknownLink)));
        assert!(matches!(by_session, Err(IdentityError::NoSession)));
        assert_eq!(world.access.passkeys(world.accounts.owner()).len(), 0);
    }

    #[tokio::test]
    async fn a_session_adds_a_passkey_without_new_codes() {
        let world = world();
        let first = enrol(&world, EnrolmentAccess::Link(link(&world).await))
            .await
            .expect("first passkey");
        let session =
            Secret::parse(&first.session.expect("signed in").secret).expect("a valid secret");

        let second = enrol(&world, EnrolmentAccess::Session(session))
            .await
            .expect("second passkey");

        assert_eq!(world.access.passkeys(world.accounts.owner()).len(), 2);
        assert_eq!(second.session, None);
        assert_eq!(second.recovery_codes, None);
    }

    #[tokio::test]
    async fn a_rejected_answer_registers_nothing_and_keeps_the_link() {
        let world = world();
        let secret = link(&world).await;
        let access = EnrolmentAccess::Link(secret);
        let challenge = world
            .enrolment
            .handle(StartPasskeyEnrolment {
                access: access.clone(),
            })
            .await
            .expect("challenge");

        let result = world
            .enrolment
            .handle(FinishPasskeyEnrolment {
                access: access.clone(),
                ceremony: challenge.ceremony,
                response: "forged".to_owned(),
                name: "Phone".to_owned(),
            })
            .await;

        assert!(matches!(result, Err(IdentityError::Ceremony(_))));
        assert!(enrol(&world, access).await.is_ok(), "the link still works");
    }

    #[tokio::test]
    async fn without_owner_no_link_is_issued() {
        let accounts = Arc::new(InMemoryAccountRepository::default());
        let handler =
            IssueEnrolmentLinkHandler::new(accounts, Arc::new(InMemoryAccessRepository::default()));

        assert!(matches!(
            handler.handle(IssueEnrolmentLink).await,
            Err(IdentityError::NoOwner)
        ));
    }
}
