//! Reading what gives access: the session behind a cookie, the page a link
//! opens, and the owner's passkeys and codes.

use std::sync::Arc;

use chrono::Utc;
use identity_domain::AccountRepository;
use identity_domain::access::{AccessRepository, LinkPurpose, Secret};
use identity_domain::value_objects::AccountId;
use sk_kernel::{Actor, QueryHandler};

use crate::{AccessOverview, IdentityError, LinkDestination, PasskeyDto};

/// Who sends a request: the account of an active session, else a visitor.
#[derive(Debug, Clone)]
pub struct Authenticate {
    pub session: Option<Secret>,
}

/// Where a sign-in link leads, if it can still be used. Opening it does not
/// use it: a mail scanner following the link must not spend it.
#[derive(Debug, Clone)]
pub struct CheckLoginLink {
    pub link: Secret,
}

#[derive(Debug)]
pub struct AccessQueryHandler<A, X> {
    accounts: Arc<A>,
    access: Arc<X>,
}

impl<A, X> AccessQueryHandler<A, X> {
    pub fn new(accounts: Arc<A>, access: Arc<X>) -> Self {
        Self { accounts, access }
    }
}

impl<A: AccountRepository, X: AccessRepository> QueryHandler<Authenticate>
    for AccessQueryHandler<A, X>
{
    type Output = Actor;
    type Error = IdentityError;

    async fn handle(&self, query: Authenticate) -> Result<Actor, IdentityError> {
        let Some(secret) = query.session else {
            return Ok(Actor::Visitor);
        };

        let Some(session) = self
            .access
            .find_session(secret.hash())
            .await?
            .filter(|session| session.is_active(Utc::now()))
        else {
            return Ok(Actor::Visitor);
        };

        Ok(match self.accounts.find(session.account()).await? {
            Some(account) => Actor::Account {
                id: *account.id().as_uuid(),
                grants: account.grants().collect(),
            },
            None => Actor::Visitor,
        })
    }
}

impl<A: AccountRepository, X: AccessRepository> QueryHandler<CheckLoginLink>
    for AccessQueryHandler<A, X>
{
    type Output = LinkDestination;
    type Error = IdentityError;

    async fn handle(&self, query: CheckLoginLink) -> Result<LinkDestination, IdentityError> {
        let link = self
            .access
            .find_login_link(query.link.hash())
            .await?
            .filter(|link| link.purpose() == LinkPurpose::EnrolPasskey)
            .ok_or(IdentityError::UnknownLink)?;
        link.check(Utc::now())?;
        let account = self
            .accounts
            .find(link.account())
            .await?
            .ok_or(IdentityError::UnknownLink)?;
        Ok(LinkDestination {
            language: account.language(),
        })
    }
}

/// What gives access to the account signed in: its passkeys, whether it has
/// a password, and how many recovery codes it has left.
#[derive(Debug, Clone)]
pub struct GetAccessOverview {
    pub actor: Actor,
}

#[derive(Debug)]
pub struct GetAccessOverviewHandler<X> {
    access: Arc<X>,
}

impl<X> GetAccessOverviewHandler<X> {
    pub fn new(access: Arc<X>) -> Self {
        Self { access }
    }
}

impl<X: AccessRepository> QueryHandler<GetAccessOverview> for GetAccessOverviewHandler<X> {
    type Output = AccessOverview;
    type Error = IdentityError;

    async fn handle(&self, query: GetAccessOverview) -> Result<AccessOverview, IdentityError> {
        let account = AccountId::from_uuid(query.actor.signed_in()?);
        let passkeys = self.access.passkeys_of(account).await?;
        Ok(AccessOverview {
            passkeys: passkeys.iter().map(PasskeyDto::from).collect(),
            unused_recovery_codes: self.access.unused_recovery_codes(account).await?,
            has_password: self.access.password_of(account).await?.is_some(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{InMemoryAccessRepository, InMemoryAccountRepository, profile};
    use chrono::TimeDelta;
    use identity_domain::Account;
    use identity_domain::access::{LoginLink, LoginLinkError, Session};
    use sk_kernel::{Grant, Language};

    fn world() -> (
        Arc<InMemoryAccessRepository>,
        AccessQueryHandler<InMemoryAccountRepository, InMemoryAccessRepository>,
        AccountId,
    ) {
        let owner = Account::register_owner(profile("owner@example.com"));
        let id = owner.id();
        let access = Arc::new(InMemoryAccessRepository::default());
        let accounts = Arc::new(InMemoryAccountRepository::with(vec![owner]));
        (
            access.clone(),
            AccessQueryHandler::new(accounts, access),
            id,
        )
    }

    #[tokio::test]
    async fn an_active_session_is_its_account() {
        let (access, handler, owner) = world();
        let (secret, session) = Session::open(owner, Utc::now());
        access.insert_session(&session).await.expect("stored");

        let actor = handler
            .handle(Authenticate {
                session: Some(secret),
            })
            .await
            .expect("query");

        assert!(actor.holds(Grant::Owner));
    }

    #[tokio::test]
    async fn no_session_unknown_or_expired_is_a_visitor() {
        let (access, handler, owner) = world();
        let (expired, session) = Session::open(
            owner,
            Utc::now() - Session::LIFETIME - TimeDelta::seconds(1),
        );
        access.insert_session(&session).await.expect("stored");

        for session in [None, Some(Secret::generate()), Some(expired)] {
            let actor = handler
                .handle(Authenticate { session })
                .await
                .expect("query");
            assert_eq!(actor, Actor::Visitor);
        }
    }

    #[tokio::test]
    async fn a_valid_link_leads_to_its_account_language() {
        let (access, handler, owner) = world();
        let (secret, link) = LoginLink::issue(owner, LinkPurpose::EnrolPasskey, Utc::now());
        access.insert_login_link(&link).await.expect("stored");

        let destination = handler
            .handle(CheckLoginLink {
                link: secret.clone(),
            })
            .await
            .expect("valid link");

        assert_eq!(destination.language, Language::French);
        assert!(
            !access.login_link_used(&secret),
            "checking does not use the link"
        );
    }

    #[tokio::test]
    async fn a_used_or_unknown_link_leads_nowhere() {
        let (access, handler, owner) = world();
        let (secret, link) = LoginLink::issue(owner, LinkPurpose::EnrolPasskey, Utc::now());
        access.insert_login_link(&link).await.expect("stored");
        access
            .use_login_link(secret.hash(), Utc::now())
            .await
            .expect("used");

        let used = handler.handle(CheckLoginLink { link: secret }).await;
        let unknown = handler
            .handle(CheckLoginLink {
                link: Secret::generate(),
            })
            .await;

        assert!(matches!(
            used,
            Err(IdentityError::Link(LoginLinkError::Used))
        ));
        assert!(matches!(unknown, Err(IdentityError::UnknownLink)));
    }

    #[tokio::test]
    async fn only_the_owner_reads_the_overview() {
        let (access, _, owner) = world();
        access.add_passkey(owner);
        let handler = GetAccessOverviewHandler::new(access);
        let actor = Actor::Account {
            id: *owner.as_uuid(),
            grants: vec![Grant::Owner],
        };

        let overview = handler
            .handle(GetAccessOverview { actor })
            .await
            .expect("owner reads");
        let visitor = handler
            .handle(GetAccessOverview {
                actor: Actor::Visitor,
            })
            .await;

        assert_eq!(overview.passkeys.len(), 1);
        assert!(!overview.has_password);
        assert!(matches!(visitor, Err(IdentityError::AccessDenied(_))));
    }
}
