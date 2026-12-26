use std::collections::BTreeSet;
use std::sync::Arc;

use blog_domain::{Article, ArticleRepository, Form, Slug, Topic, TopicRepository, Version};
use sk_kernel::CommandHandler;
use uuid::Uuid;

use crate::BlogError;

/// An article read from content files: an article already at one of its
/// addresses is replaced, so importing again updates without duplicates.
#[derive(Debug, Clone)]
pub struct ImportedArticle {
    pub topics: Vec<Slug>,
    pub featured: bool,
    pub versions: Vec<Version>,
}

/// Imports topics and articles from content files. An article may file
/// itself under a topic imported earlier.
#[derive(Debug, Clone)]
pub struct ImportArticles {
    pub topics: Vec<Topic>,
    pub articles: Vec<ImportedArticle>,
}

/// What an import changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImportReport {
    pub topics: usize,
    pub articles: usize,
    pub drafts: usize,
}

#[derive(Debug)]
pub struct ImportArticlesHandler<R> {
    blog: Arc<R>,
}

impl<R> ImportArticlesHandler<R> {
    pub fn new(blog: Arc<R>) -> Self {
        Self { blog }
    }
}

impl<R: ArticleRepository + TopicRepository> ImportArticlesHandler<R> {
    /// Builds every article before anything is written, so a bad file
    /// changes nothing.
    async fn prepare(&self, command: &ImportArticles) -> Result<Vec<Article>, BlogError> {
        let mut known = BTreeSet::new();

        for topic in &command.topics {
            if !known.insert(topic.slug().clone()) {
                return Err(BlogError::DuplicateTopic(topic.slug().clone()));
            }
        }

        for topic in self.blog.topics().await? {
            known.insert(topic.slug().clone());
        }

        let mut articles: Vec<Article> = Vec::new();

        for imported in &command.articles {
            if let Some(unknown) = imported.topics.iter().find(|topic| !known.contains(*topic)) {
                return Err(BlogError::UnknownTopic(unknown.clone()));
            }

            let existing = self.existing(imported).await?;
            let created = existing.as_ref().map_or_else(
                || {
                    imported
                        .versions
                        .iter()
                        .map(Version::written)
                        .min()
                        .unwrap_or_default()
                },
                Article::created,
            );
            let id = existing.as_ref().map_or_else(Uuid::new_v4, Article::id);
            let article = Article::restore(
                id,
                imported.topics.clone(),
                imported.featured,
                imported.versions.clone(),
                created,
            )?
            // A file does not say its form: a workshop stays one.
            .told_as(existing.as_ref().map_or_else(Form::default, Article::form));

            for version in article.versions() {
                let taken = articles.iter().any(|other| {
                    other
                        .version(version.language())
                        .is_some_and(|other| other.slug() == version.slug())
                });

                if taken {
                    return Err(BlogError::SlugTaken {
                        language: version.language(),
                        slug: version.slug().clone(),
                    });
                }
            }

            articles.push(article);
        }

        Ok(articles)
    }

    /// The stored article at one of the addresses of `imported`.
    ///
    /// # Errors
    ///
    /// [`BlogError::SlugTaken`] when its addresses lead to two different
    /// stored articles.
    async fn existing(&self, imported: &ImportedArticle) -> Result<Option<Article>, BlogError> {
        let mut found: Option<Article> = None;

        for version in &imported.versions {
            let Some(article) = self
                .blog
                .find_by_slug(version.language(), version.slug())
                .await?
            else {
                continue;
            };

            match &found {
                Some(other) if other.id() != article.id() => {
                    return Err(BlogError::SlugTaken {
                        language: version.language(),
                        slug: version.slug().clone(),
                    });
                }
                _ => found = Some(article),
            }
        }

        Ok(found)
    }
}

impl<R: ArticleRepository + TopicRepository> CommandHandler<ImportArticles>
    for ImportArticlesHandler<R>
{
    type Output = ImportReport;
    type Error = BlogError;

    async fn handle(&self, command: ImportArticles) -> Result<ImportReport, BlogError> {
        let articles = self.prepare(&command).await?;

        for topic in &command.topics {
            self.blog.save_topic(topic).await?;
        }

        for article in &articles {
            self.blog.save(article).await?;
        }

        Ok(ImportReport {
            topics: command.topics.len(),
            articles: articles.len(),
            drafts: articles
                .iter()
                .filter(|article| !article.is_published())
                .count(),
        })
    }
}

#[cfg(test)]
mod tests {
    use blog_domain::Language;

    use super::*;
    use crate::testing::{InMemoryBlog, slug, topic, version};

    fn import(versions: Vec<Version>, topics: &[&str]) -> ImportArticles {
        ImportArticles {
            topics: vec![topic("rust", "Rust", "Rust")],
            articles: vec![ImportedArticle {
                topics: topics.iter().map(|value| slug(value)).collect(),
                featured: false,
                versions,
            }],
        }
    }

    #[tokio::test]
    async fn importing_again_updates_the_same_article() {
        let blog = Arc::new(InMemoryBlog::default());
        let handler = ImportArticlesHandler::new(Arc::clone(&blog));

        let first = handler
            .handle(import(
                vec![version(Language::French, "le-cache", "Le cache", true)],
                &["rust"],
            ))
            .await
            .expect("imported");
        let id = blog.all().await.expect("read")[0].id();
        handler
            .handle(import(
                vec![
                    version(Language::French, "le-cache", "Le cache, revu", true),
                    version(Language::English, "caching", "Caching", false),
                ],
                &["rust"],
            ))
            .await
            .expect("imported again");

        let all = blog.all().await.expect("read");
        assert_eq!(
            first,
            ImportReport {
                topics: 1,
                articles: 1,
                drafts: 0
            }
        );
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].id(), id);
        assert_eq!(all[0].versions().len(), 2);
    }

    #[tokio::test]
    async fn an_unknown_topic_changes_nothing() {
        let blog = Arc::new(InMemoryBlog::default());
        let handler = ImportArticlesHandler::new(Arc::clone(&blog));

        let refused = handler
            .handle(import(
                vec![version(Language::French, "x", "X", true)],
                &["go"],
            ))
            .await;

        assert!(matches!(refused, Err(BlogError::UnknownTopic(topic)) if topic.as_str() == "go"));
        assert_eq!(blog.topics().await.expect("read"), []);
    }
}
