use chrono::{DateTime, Utc};
use discussion_domain::ValidationError;
use sk_document::FigureProblem;
use sk_kernel::{AccessDenied, RepositoryError};

/// Why a discussion use case could not complete.
#[derive(Debug, thiserror::Error)]
pub enum DiscussionError {
    /// Also the answer about a comment the actor may not read.
    #[error("no such comment")]
    UnknownComment,

    /// Nothing published goes by this name.
    #[error("there is nothing to comment here")]
    UnknownTarget,

    #[error("the owner blocked this account")]
    Blocked,

    #[error("too many comments within the hour, until {again}")]
    TooMany { again: DateTime<Utc> },

    #[error("the owner cannot be blocked")]
    OwnerBlocked,

    #[error(transparent)]
    Figure(#[from] FigureProblem),

    #[error(transparent)]
    Denied(#[from] AccessDenied),

    #[error(transparent)]
    Invalid(#[from] ValidationError),

    #[error(transparent)]
    Repository(#[from] RepositoryError),
}
