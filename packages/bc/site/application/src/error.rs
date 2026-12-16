use site_domain::{JourneyStep, QuoteSlug};
use sk_kernel::RepositoryError;

/// Why a site use case could not complete.
#[derive(Debug, thiserror::Error)]
pub enum SiteError {
    #[error("the quote `{0}` is listed twice")]
    DuplicateQuote(QuoteSlug),

    #[error("the journey step `{0}` is given two quotes")]
    DuplicateJourneyStep(JourneyStep),

    #[error("the journey names the quote `{0}`, which does not exist")]
    UnknownQuote(QuoteSlug),

    #[error(transparent)]
    Repository(#[from] RepositoryError),
}
