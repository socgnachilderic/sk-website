use identity_domain::value_objects::Email;
use sk_kernel::RepositoryError;

/// Why an identity use case could not complete.
#[derive(Debug, thiserror::Error)]
pub enum IdentityError {
    #[error("a user with the email `{0}` already exists")]
    EmailAlreadyUsed(Email),

    #[error("a superuser already exists")]
    SuperuserAlreadyExists,

    #[error(transparent)]
    Repository(#[from] RepositoryError),
}
