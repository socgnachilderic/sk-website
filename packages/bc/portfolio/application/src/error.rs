use portfolio_domain::{Slug, ValidationError};
use sk_kernel::{AccessDenied, RepositoryError};

/// Why a portfolio use case could not complete.
#[derive(Debug, thiserror::Error)]
pub enum PortfolioError {
    #[error(transparent)]
    Denied(#[from] AccessDenied),

    #[error(transparent)]
    Invalid(#[from] ValidationError),

    #[error("no case study is at `{0}`")]
    UnknownCaseStudy(Slug),

    #[error("the case study `{0}` is listed twice")]
    DuplicateCaseStudy(Slug),

    #[error("the client did not agree to their project being told")]
    NotAgreed,

    #[error("the address `{0}` tells what the client keeps private")]
    PrivateSlug(Slug),

    #[error("the technology `{0}` is listed twice")]
    DuplicateTechnology(Slug),

    #[error("the case study `{case_study}` uses `{technology}`, which is not a known technology")]
    UnknownTechnology { case_study: Slug, technology: Slug },

    #[error(transparent)]
    Figure(#[from] sk_document::FigureProblem),

    #[error(transparent)]
    Repository(#[from] RepositoryError),
}
