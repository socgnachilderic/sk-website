use identity_domain::ValidationError;
use identity_domain::access::LoginLinkError;
use identity_domain::value_objects::Email;
use sk_kernel::{AccessDenied, RepositoryError};

use crate::ports::CeremonyError;

/// Why an identity use case could not complete.
#[derive(Debug, thiserror::Error)]
pub enum IdentityError {
    #[error("an account with the email `{0}` already exists")]
    EmailAlreadyUsed(Email),

    #[error("an owner already exists")]
    OwnerAlreadyExists,

    #[error("the owner is not registered")]
    NoOwner,

    #[error("unknown sign-in link")]
    UnknownLink,

    #[error(transparent)]
    Link(#[from] LoginLinkError),

    #[error("the session is unknown or has expired")]
    NoSession,

    #[error("the owner has no passkey yet")]
    NoPasskey,

    #[error("unknown or already used recovery code")]
    InvalidRecoveryCode,

    #[error(transparent)]
    Ceremony(#[from] CeremonyError),

    #[error(transparent)]
    AccessDenied(#[from] AccessDenied),

    #[error(transparent)]
    Validation(#[from] ValidationError),

    #[error(transparent)]
    Repository(#[from] RepositoryError),
}
