use std::sync::Arc;

use identity_domain::{Account, AccountRepository, Profile};
use sk_kernel::CommandHandler;

use crate::{AccountDto, IdentityError};

/// Registers a new member. Each email address belongs to one account only.
#[derive(Debug, Clone)]
pub struct RegisterMember {
    pub profile: Profile,
}

#[derive(Debug)]
pub struct RegisterMemberHandler<R> {
    accounts: Arc<R>,
}

impl<R> RegisterMemberHandler<R> {
    pub fn new(accounts: Arc<R>) -> Self {
        Self { accounts }
    }
}

impl<R: AccountRepository> CommandHandler<RegisterMember> for RegisterMemberHandler<R> {
    type Output = AccountDto;
    type Error = IdentityError;

    async fn handle(&self, command: RegisterMember) -> Result<AccountDto, IdentityError> {
        let email = &command.profile.email;

        if self.accounts.find_by_email(email).await?.is_some() {
            return Err(IdentityError::EmailAlreadyUsed(email.clone()));
        }

        let account = Account::register(command.profile);
        self.accounts.insert(&account).await?;

        Ok(AccountDto::from(&account))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{InMemoryAccountRepository, profile};

    #[tokio::test]
    async fn registers_a_member() {
        let accounts = Arc::new(InMemoryAccountRepository::default());
        let handler = RegisterMemberHandler::new(accounts.clone());

        let account = handler
            .handle(RegisterMember {
                profile: profile("ada@example.com"),
            })
            .await
            .expect("registration succeeds");

        assert_eq!(account.email, "ada@example.com");
        assert!(!account.is_owner);
        assert_eq!(accounts.len(), 1);
    }

    #[tokio::test]
    async fn rejects_an_email_already_used() {
        let accounts = Arc::new(InMemoryAccountRepository::default());
        let handler = RegisterMemberHandler::new(accounts.clone());
        let command = RegisterMember {
            profile: profile("ada@example.com"),
        };
        handler
            .handle(command.clone())
            .await
            .expect("first registration succeeds");

        let result = handler.handle(command).await;

        assert!(matches!(result, Err(IdentityError::EmailAlreadyUsed(_))));
        assert_eq!(accounts.len(), 1);
    }
}
