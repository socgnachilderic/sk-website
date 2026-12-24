//! Setting the site up: while it has no owner, the first person to fill in
//! the setup page becomes it. Their account is created at the identity
//! provider too, or linked to the one it already has there once the password
//! proves it is theirs. While the provider is away, the account lives on the
//! site alone and is linked at its first sign-in through the provider.

use std::sync::Arc;

use chrono::Utc;
use identity_domain::access::{
    AccessRepository, Identifier, Password, PasswordDigest, ProviderLink,
};
use identity_domain::{Account, AccountRepository, Profile};
use sk_kernel::CommandHandler;

use super::sign_in::open_session;
use crate::ports::{IdentityProvider, NewProviderUser, ProviderError, ProviderIdentity};
use crate::{IdentityError, IssuedSecret};

/// Registers the owner from the setup page, with their password, and signs
/// them in.
#[derive(Clone)]
pub struct SetUpOwner {
    pub profile: Profile,
    pub password: String,
}

impl std::fmt::Debug for SetUpOwner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SetUpOwner")
            .field("profile", &self.profile)
            .finish_non_exhaustive()
    }
}

#[derive(Debug)]
pub struct SetUpHandler<A, X, P> {
    accounts: Arc<A>,
    access: Arc<X>,
    provider: Arc<P>,
}

impl<A, X, P> SetUpHandler<A, X, P> {
    pub fn new(accounts: Arc<A>, access: Arc<X>, provider: Arc<P>) -> Self {
        Self {
            accounts,
            access,
            provider,
        }
    }
}

impl<A: AccountRepository, X, P: IdentityProvider> SetUpHandler<A, X, P> {
    /// Whether the site still waits for its owner.
    ///
    /// # Errors
    ///
    /// [`IdentityError::Repository`] when the accounts cannot be read.
    pub async fn is_needed(&self) -> Result<bool, IdentityError> {
        Ok(self.accounts.find_owner().await?.is_none())
    }

    /// The owner's user at the provider: created, or found and proven by the
    /// password. `None` while the provider is away.
    async fn provider_user(
        &self,
        command: &SetUpOwner,
    ) -> Result<Option<ProviderIdentity>, IdentityError> {
        let profile = &command.profile;
        let user = NewProviderUser {
            email: profile.email.clone(),
            first_name: profile.name.first_name().to_owned(),
            last_name: profile.name.last_name().to_owned(),
            password: command.password.clone(),
        };

        match self.provider.register(&user).await {
            Ok(identity) => Ok(Some(identity)),
            Err(ProviderError::Unreachable(_)) => Ok(None),
            Err(ProviderError::Refused(_)) => {
                let email = Identifier::Email(profile.email.clone());

                match self
                    .provider
                    .sign_in_with_password(&email, &command.password)
                    .await
                {
                    Ok(identity) => Ok(Some(identity)),
                    Err(ProviderError::Unreachable(_)) => Ok(None),
                    Err(ProviderError::Refused(_)) => Err(IdentityError::ProviderAccountTaken),
                }
            }
        }
    }
}

impl<A: AccountRepository, X: AccessRepository, P: IdentityProvider> CommandHandler<SetUpOwner>
    for SetUpHandler<A, X, P>
{
    type Output = IssuedSecret;
    type Error = IdentityError;

    async fn handle(&self, command: SetUpOwner) -> Result<IssuedSecret, IdentityError> {
        if !self.is_needed().await? {
            return Err(IdentityError::OwnerAlreadyExists);
        }

        let password = Password::new(&command.password)?;
        let email = &command.profile.email;

        if self.accounts.find_by_email(email).await?.is_some() {
            return Err(IdentityError::EmailAlreadyUsed(email.clone()));
        }

        let identity = self.provider_user(&command).await?;

        let account = Account::register_owner(command.profile);
        // The unique owner index refuses a second owner set up at the same
        // time.
        self.accounts.insert(&account).await?;
        let now = Utc::now();

        if let Some(identity) = identity {
            let link = ProviderLink::new(
                account.id(),
                self.provider.name(),
                &identity.subject,
                &identity.username,
            )?;
            self.access.save_provider_link(&link, now).await?;
            // The copy the site checks while the provider is away.
            let copy = PasswordDigest::copy_of(&command.password);
            self.access.set_password(account.id(), &copy, now).await?;
        } else {
            self.access
                .set_password(account.id(), &password.hash(), now)
                .await?;
        }

        open_session(self.access.as_ref(), account.id()).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{CredentialsHandler, SignInWithPassword};
    use crate::testing::{
        FakeProvider, InMemoryAccessRepository, InMemoryAccountRepository, RecordingSender, profile,
    };

    const PASSWORD: &str = "correct horse battery";

    struct World {
        accounts: Arc<InMemoryAccountRepository>,
        access: Arc<InMemoryAccessRepository>,
        provider: Arc<FakeProvider>,
        handler: SetUpHandler<InMemoryAccountRepository, InMemoryAccessRepository, FakeProvider>,
    }

    fn world() -> World {
        let accounts = Arc::new(InMemoryAccountRepository::default());
        let access = Arc::new(InMemoryAccessRepository::default());
        let provider = Arc::new(FakeProvider::default());
        World {
            handler: SetUpHandler::new(accounts.clone(), access.clone(), provider.clone()),
            accounts,
            access,
            provider,
        }
    }

    fn set_up(email: &str, password: &str) -> SetUpOwner {
        SetUpOwner {
            profile: profile(email),
            password: password.to_owned(),
        }
    }

    #[tokio::test]
    async fn the_owner_is_created_at_the_provider_and_linked() {
        let world = world();

        world
            .handler
            .handle(set_up("ada@example.com", PASSWORD))
            .await
            .expect("set up");

        let owner = world.accounts.owner();
        assert!(world.provider.registered("ada@example.com"));
        assert!(
            world
                .access
                .provider_link(owner, "fake")
                .await
                .expect("read")
                .is_some()
        );
        assert_eq!(world.access.session_count(), 1);
        assert!(!world.handler.is_needed().await.expect("read"));
    }

    #[tokio::test]
    async fn a_user_the_provider_has_already_is_linked_by_its_password() {
        let world = world();
        world.provider.knows("ada@example.com", PASSWORD);

        let result = world
            .handler
            .handle(set_up("ada@example.com", PASSWORD))
            .await;

        assert!(result.is_ok());
        assert!(!world.provider.registered("ada@example.com"));
    }

    #[tokio::test]
    async fn another_password_does_not_take_a_users_place() {
        let world = world();
        world
            .provider
            .knows("ada@example.com", "their own password");

        let result = world
            .handler
            .handle(set_up("ada@example.com", PASSWORD))
            .await;

        assert!(matches!(result, Err(IdentityError::ProviderAccountTaken)));
        assert!(world.handler.is_needed().await.expect("read"));
    }

    #[tokio::test]
    async fn while_the_provider_is_away_the_owner_lives_on_the_site() {
        let world = world();
        world.provider.go_away(true);

        world
            .handler
            .handle(set_up("ada@example.com", PASSWORD))
            .await
            .expect("set up");

        let sign_in = CredentialsHandler::new(
            world.accounts.clone(),
            world.access.clone(),
            Arc::new(RecordingSender::default()),
            world.provider.clone(),
        );
        assert!(
            sign_in
                .handle(SignInWithPassword {
                    identifier: "ada@example.com".to_owned(),
                    password: PASSWORD.to_owned(),
                    origin: None,
                })
                .await
                .is_ok()
        );
    }

    #[tokio::test]
    async fn the_site_is_set_up_once() {
        let world = world();
        world
            .handler
            .handle(set_up("ada@example.com", PASSWORD))
            .await
            .expect("set up");

        let second = world
            .handler
            .handle(set_up("grace@example.com", PASSWORD))
            .await;
        let short = self::world()
            .handler
            .handle(set_up("grace@example.com", "short"))
            .await;

        assert!(matches!(second, Err(IdentityError::OwnerAlreadyExists)));
        assert!(matches!(short, Err(IdentityError::Validation(_))));
    }
}
