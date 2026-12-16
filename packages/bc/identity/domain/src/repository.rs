use std::future::Future;

use sk_kernel::RepositoryError;

use crate::Account;
use crate::value_objects::{AccountId, Email};

/// Persistence port for [`Account`]s, implemented by the infrastructure layer.
pub trait AccountRepository: Send + Sync {
    /// Inserts a new account.
    fn insert(&self, account: &Account)
    -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// Returns the owner of the website, if registered.
    fn find_owner(&self) -> impl Future<Output = Result<Option<Account>, RepositoryError>> + Send;

    fn find(
        &self,
        id: AccountId,
    ) -> impl Future<Output = Result<Option<Account>, RepositoryError>> + Send;

    fn find_by_email(
        &self,
        email: &Email,
    ) -> impl Future<Output = Result<Option<Account>, RepositoryError>> + Send;
}
