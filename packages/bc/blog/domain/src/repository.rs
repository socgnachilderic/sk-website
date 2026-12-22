use std::future::Future;

use sk_kernel::{Language, RepositoryError, Slug};
use uuid::Uuid;

use crate::{Article, Topic};

/// Persistence port for articles.
pub trait ArticleRepository: Send + Sync {
    /// Inserts the article, or replaces the one with the same id, versions
    /// and topics included.
    fn save(&self, article: &Article) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn find(
        &self,
        id: Uuid,
    ) -> impl Future<Output = Result<Option<Article>, RepositoryError>> + Send;

    /// The article whose version in `language` has `slug`.
    fn find_by_slug(
        &self,
        language: Language,
        slug: &Slug,
    ) -> impl Future<Output = Result<Option<Article>, RepositoryError>> + Send;

    /// Every article, drafts, archive and trash included, the latest
    /// written first.
    fn all(&self) -> impl Future<Output = Result<Vec<Article>, RepositoryError>> + Send;

    /// Forgets the article; nothing happens when there is none.
    fn delete(&self, id: Uuid) -> impl Future<Output = Result<(), RepositoryError>> + Send;
}

/// Persistence port for the topics articles are filed under.
pub trait TopicRepository: Send + Sync {
    /// Inserts the topic, or renames the one with the same slug.
    fn save_topic(&self, topic: &Topic)
    -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// Every topic, in the order the owner set.
    fn topics(&self) -> impl Future<Output = Result<Vec<Topic>, RepositoryError>> + Send;

    /// Forgets the topic; the articles filed under it no longer are.
    /// Nothing happens when there is none.
    fn delete_topic(&self, slug: &Slug)
    -> impl Future<Output = Result<(), RepositoryError>> + Send;
}
