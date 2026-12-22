use std::sync::Arc;

use identity_domain::AccountRepository;
use sk_kernel::QueryHandler;

use crate::{AccountDto, IdentityError};

/// Reads the profile of the website owner, if registered.
#[derive(Debug, Clone, Copy, Default)]
pub struct GetOwnerProfile;

#[derive(Debug)]
pub struct GetOwnerProfileHandler<R> {
    accounts: Arc<R>,
}

impl<R> GetOwnerProfileHandler<R> {
    pub fn new(accounts: Arc<R>) -> Self {
        Self { accounts }
    }
}

impl<R: AccountRepository> QueryHandler<GetOwnerProfile> for GetOwnerProfileHandler<R> {
    type Output = Option<AccountDto>;
    type Error = IdentityError;

    async fn handle(&self, _query: GetOwnerProfile) -> Result<Option<AccountDto>, IdentityError> {
        let owner = self.accounts.find_owner().await?;
        Ok(owner.as_ref().map(AccountDto::from))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{InMemoryAccountRepository, profile};
    use identity_domain::Account;

    #[tokio::test]
    async fn returns_nothing_without_owner() {
        let accounts = Arc::new(InMemoryAccountRepository::with(vec![Account::register(
            profile("ada@example.com"),
        )]));

        let owner = GetOwnerProfileHandler::new(accounts)
            .handle(GetOwnerProfile)
            .await
            .expect("query succeeds");

        assert_eq!(owner, None);
    }

    #[tokio::test]
    async fn returns_the_owner_profile() {
        let accounts = Arc::new(InMemoryAccountRepository::with(vec![
            Account::register(profile("ada@example.com")),
            Account::register_owner(profile("owner@example.com")),
        ]));

        let owner = GetOwnerProfileHandler::new(accounts)
            .handle(GetOwnerProfile)
            .await
            .expect("query succeeds");

        assert_eq!(owner.map(|o| o.email), Some("owner@example.com".to_owned()));
    }
}
