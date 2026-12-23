use std::sync::Arc;

use identity_domain::{Account, AccountRepository, Profile};
use sk_kernel::CommandHandler;

use crate::{AccountDto, IdentityError};

/// Registers the owner of the website. There can be only one.
#[derive(Debug, Clone)]
pub struct RegisterOwner {
    pub profile: Profile,
}

#[derive(Debug)]
pub struct RegisterOwnerHandler<R> {
    accounts: Arc<R>,
}

impl<R> RegisterOwnerHandler<R> {
    pub fn new(accounts: Arc<R>) -> Self {
        Self { accounts }
    }
}

impl<R: AccountRepository> CommandHandler<RegisterOwner> for RegisterOwnerHandler<R> {
    type Output = AccountDto;
    type Error = IdentityError;

    async fn handle(&self, command: RegisterOwner) -> Result<AccountDto, IdentityError> {
        if self.accounts.find_owner().await?.is_some() {
            return Err(IdentityError::OwnerAlreadyExists);
        }

        let email = &command.profile.email;

        if self.accounts.find_by_email(email).await?.is_some() {
            return Err(IdentityError::EmailAlreadyUsed(email.clone()));
        }

        let account = Account::register_owner(command.profile);
        self.accounts.insert(&account).await?;

        Ok(AccountDto::from(&account))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{RegisterMember, RegisterMemberHandler};
    use crate::testing::{InMemoryAccountRepository, profile};

    #[tokio::test]
    async fn registers_the_owner() {
        let accounts = Arc::new(InMemoryAccountRepository::default());
        let handler = RegisterOwnerHandler::new(accounts);

        let account = handler
            .handle(RegisterOwner {
                profile: profile("owner@example.com"),
            })
            .await
            .expect("registration succeeds");

        assert!(account.is_owner);
    }

    #[tokio::test]
    async fn refuses_a_second_owner() {
        let accounts = Arc::new(InMemoryAccountRepository::default());
        let handler = RegisterOwnerHandler::new(accounts.clone());
        handler
            .handle(RegisterOwner {
                profile: profile("owner@example.com"),
            })
            .await
            .expect("first owner is registered");

        let result = handler
            .handle(RegisterOwner {
                profile: profile("other@example.com"),
            })
            .await;

        assert!(matches!(result, Err(IdentityError::OwnerAlreadyExists)));
        assert_eq!(accounts.len(), 1);
    }

    #[tokio::test]
    async fn refuses_an_email_used_by_a_member() {
        let accounts = Arc::new(InMemoryAccountRepository::default());
        RegisterMemberHandler::new(accounts.clone())
            .handle(RegisterMember {
                profile: profile("ada@example.com"),
            })
            .await
            .expect("member is registered");

        let result = RegisterOwnerHandler::new(accounts)
            .handle(RegisterOwner {
                profile: profile("ada@example.com"),
            })
            .await;

        assert!(matches!(result, Err(IdentityError::EmailAlreadyUsed(_))));
    }
}
