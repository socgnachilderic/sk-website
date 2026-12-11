use std::future::Future;

use sk_kernel::RepositoryError;

use crate::User;
use crate::value_objects::Email;

/// Persistence port for [`User`]s, implemented by the infrastructure layer.
pub trait UserRepository: Send + Sync {
    /// Inserts a new user.
    fn insert(&self, user: &User) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// Returns the superuser — the owner of the website — if one exists.
    fn find_superuser(&self) -> impl Future<Output = Result<Option<User>, RepositoryError>> + Send;

    fn find_by_email(
        &self,
        email: &Email,
    ) -> impl Future<Output = Result<Option<User>, RepositoryError>> + Send;
}
