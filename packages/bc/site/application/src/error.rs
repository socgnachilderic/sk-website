use site_domain::{JourneyStep, QuoteSlug, ValidationError};
use sk_kernel::{AccessDenied, RepositoryError};

/// Why a site use case could not complete.
#[derive(Debug, thiserror::Error)]
pub enum SiteError {
    #[error("the quote `{0}` is listed twice")]
    DuplicateQuote(QuoteSlug),

    #[error("the journey step `{0}` is given two quotes")]
    DuplicateJourneyStep(JourneyStep),

    #[error("the journey names the quote `{0}`, which does not exist")]
    UnknownQuote(QuoteSlug),

    #[error("the book `{0}` is listed twice")]
    DuplicateBook(String),

    #[error("the book `{book}` keeps the quote `{quote}`, which does not exist")]
    UnknownPassage { book: String, quote: QuoteSlug },

    #[error("the post `{0}` is listed twice")]
    DuplicatePost(String),

    #[error("nothing has the name `{0}`")]
    Unknown(String),

    #[error("the quote is kept from the book `{book}`: change the book first")]
    QuoteInUse { book: String },

    #[error("a name needs a letter or a digit")]
    Nameless,

    #[error(transparent)]
    Denied(#[from] AccessDenied),

    #[error(transparent)]
    Invalid(#[from] ValidationError),

    #[error(transparent)]
    Figure(#[from] sk_document::FigureProblem),

    #[error(transparent)]
    Repository(#[from] RepositoryError),
}
