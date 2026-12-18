use portfolio_domain::Slug;
use sk_kernel::RepositoryError;

/// Why a portfolio use case could not complete.
#[derive(Debug, thiserror::Error)]
pub enum PortfolioError {
    #[error("the case study `{0}` is listed twice")]
    DuplicateCaseStudy(Slug),

    #[error("the technology `{0}` is listed twice")]
    DuplicateTechnology(Slug),

    #[error("the case study `{case_study}` uses `{technology}`, which is not a known technology")]
    UnknownTechnology { case_study: Slug, technology: Slug },

    #[error(transparent)]
    Repository(#[from] RepositoryError),
}
