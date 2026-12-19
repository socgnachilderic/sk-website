use sk_kernel::{AccessDenied, RepositoryError};

/// Why an audience use case could not complete.
#[derive(Debug, thiserror::Error)]
pub enum AudienceError {
    #[error(transparent)]
    AccessDenied(#[from] AccessDenied),

    #[error("a period ends after it starts and lasts {most} days at most")]
    Period { most: i64 },

    #[error(transparent)]
    Repository(#[from] RepositoryError),
}
