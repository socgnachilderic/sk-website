use identity_domain::ValidationError;
use identity_domain::access::LoginLinkError;
use identity_domain::value_objects::Email;
use sk_kernel::{AccessDenied, RepositoryError};

use crate::ports::{CeremonyError, DeliveryError, ProviderError};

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

    #[error("no invitation has this identifier")]
    UnknownInvitation,

    /// The email belongs to the owner, who cannot be invited.
    #[error("the owner cannot be invited")]
    OwnerInvited,

    /// The owner has their own way in, and their account stays.
    #[error("not for the owner's account")]
    NotForOwner,

    /// What was typed to confirm is not the account's address.
    #[error("the confirmation does not match")]
    NotConfirmed,

    #[error("the account has no passkey yet")]
    NoPasskey,

    /// The identifier, the password or both are wrong; which one is not told.
    #[error("unknown identifier or wrong password")]
    InvalidCredentials,

    /// The one-time code is wrong, expired, used or exhausted; a new one must
    /// be asked for after the first wrong attempts.
    #[error("wrong or expired one-time code")]
    InvalidOneTimeCode,

    #[error(transparent)]
    Delivery(#[from] DeliveryError),

    /// The identity provider holds this account's password and could not
    /// change it.
    #[error(transparent)]
    Provider(#[from] ProviderError),

    /// The identity provider already has a user with this email address, and
    /// the password given is not theirs.
    #[error("the identity provider already has a user with this email and another password")]
    ProviderAccountTaken,

    #[error("unknown or already used recovery code")]
    InvalidRecoveryCode,

    /// Too many wrong guesses: the next attempt must wait until `until`.
    #[error("too many failed sign-ins, the next attempt must wait until {until}")]
    TooManyAttempts {
        until: chrono::DateTime<chrono::Utc>,
    },

    #[error(transparent)]
    Ceremony(#[from] CeremonyError),

    #[error(transparent)]
    AccessDenied(#[from] AccessDenied),

    #[error(transparent)]
    Validation(#[from] ValidationError),

    #[error(transparent)]
    Repository(#[from] RepositoryError),
}
