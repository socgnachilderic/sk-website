use std::error::Error as StdError;

type BoxedError = Box<dyn StdError + Send + Sync + 'static>;

/// Failure of a repository, independent of the storage technology behind it.
///
/// The domain declares repository traits returning this error, so it never
/// depends on a database crate; the infrastructure wraps its own errors in it.
#[derive(Debug, thiserror::Error)]
pub enum RepositoryError {
    /// The storage could not be reached or rejected the operation.
    #[error("storage failure")]
    Storage(#[source] BoxedError),

    /// A stored record no longer satisfies the domain invariants.
    #[error("stored record is invalid: {0}")]
    CorruptedRecord(String),
}

impl RepositoryError {
    pub fn storage(error: impl StdError + Send + Sync + 'static) -> Self {
        Self::Storage(Box::new(error))
    }
}
