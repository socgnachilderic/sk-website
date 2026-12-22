use sk_kernel::RepositoryError;

/// Why a geography use case could not complete.
#[derive(Debug, thiserror::Error)]
pub enum GeographyError {
    #[error(transparent)]
    Validation(#[from] geography_domain::ValidationError),

    #[error("no country has the code `{0}`")]
    UnknownCountry(String),

    #[error("the country has no city with this id")]
    UnknownCity,

    #[error(transparent)]
    Repository(#[from] RepositoryError),
}
