use client_domain::ValidationError;
use sk_kernel::{AccessDenied, RepositoryError};

use crate::ports::{ClientAccountError, DocumentStoreError, MailError};

/// Why a client use case could not complete.
#[derive(Debug, thiserror::Error)]
pub enum ClientError {
    #[error("no such request")]
    UnknownRequest,

    /// Also the answer about an organisation the actor has no part in.
    #[error("no such organisation")]
    UnknownOrganisation,

    /// Also the answer about a project of someone else's.
    #[error("no such project")]
    UnknownProject,

    /// Also the answer about a document of another project.
    #[error("no such document")]
    UnknownDocument,

    /// Also the answer about a feedback nobody published.
    #[error("no such feedback")]
    UnknownFeedback,

    #[error("no such member")]
    UnknownMember,

    #[error("too many requests from this address today")]
    TooManyRequests,

    #[error("the space needs at least one person")]
    NobodyInvited,

    #[error("the owner of the site cannot be a client")]
    OwnerInvited,

    #[error(transparent)]
    Store(#[from] DocumentStoreError),

    #[error(transparent)]
    Undelivered(#[from] MailError),

    #[error(transparent)]
    Denied(#[from] AccessDenied),

    #[error(transparent)]
    Invalid(#[from] ValidationError),

    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

impl From<ClientAccountError> for ClientError {
    fn from(error: ClientAccountError) -> Self {
        match error {
            ClientAccountError::Owner => Self::OwnerInvited,
            ClientAccountError::Refused => Self::Invalid(ValidationError::InvalidEmail),
            ClientAccountError::Undelivered(error) => Self::Undelivered(error),
            ClientAccountError::Repository(error) => Self::Repository(error),
        }
    }
}
