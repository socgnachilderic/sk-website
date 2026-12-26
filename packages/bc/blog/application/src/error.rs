use blog_domain::{Language, Slug, ValidationError};
use sk_kernel::{AccessDenied, RepositoryError};
use uuid::Uuid;

/// Why a blog use case could not complete.
#[derive(Debug, thiserror::Error)]
pub enum BlogError {
    #[error(transparent)]
    Denied(#[from] AccessDenied),

    #[error(transparent)]
    Invalid(#[from] ValidationError),

    #[error("no article has the id {0}")]
    UnknownArticle(Uuid),

    #[error("another article is already at `{slug}` in {language}")]
    SlugTaken { language: Language, slug: Slug },

    #[error("the topic `{0}` is listed twice")]
    DuplicateTopic(Slug),

    #[error("the article files itself under `{0}`, which is not a known topic")]
    UnknownTopic(Slug),

    #[error("a topic is already at `{0}`")]
    TopicTaken(Slug),

    #[error("a topic is named after a word or more")]
    UnnamedTopic,

    #[error(transparent)]
    Figure(#[from] sk_document::FigureProblem),

    #[error(transparent)]
    Repository(#[from] RepositoryError),
}
