//! What the owner works on: every article with where each language stands,
//! and one article whole, drafts included, to edit.

use blog_domain::{ArticleRepository, TopicRepository, Version};
use chrono::{DateTime, Utc};
use sk_kernel::{Actor, Grant, Place, QueryHandler};
use uuid::Uuid;

use super::BlogQueryHandler;
use crate::BlogError;
use crate::dto::{ArticleLine, EditableArticle, EditableVersion, LineVersion, OwnerTopic};

/// Every article, drafts included, the latest written first: the owner's.
#[derive(Debug, Clone)]
pub struct OwnerArticles {
    pub actor: Actor,
}

/// One article, every version with its draft, for the owner to edit.
#[derive(Debug, Clone)]
pub struct EditArticle {
    pub actor: Actor,
    pub id: Uuid,
}

/// Every topic, in the owner's order, with the articles filed under each.
#[derive(Debug, Clone)]
pub struct OwnerTopics {
    pub actor: Actor,
}

fn published(version: &Version) -> Option<DateTime<Utc>> {
    version.publication().map(blog_domain::Publication::first)
}

impl<R: ArticleRepository + TopicRepository> QueryHandler<OwnerArticles> for BlogQueryHandler<R> {
    type Output = Vec<ArticleLine>;
    type Error = BlogError;

    async fn handle(&self, query: OwnerArticles) -> Result<Vec<ArticleLine>, BlogError> {
        query.actor.require(Grant::Owner)?;
        let mut articles = self.blog.all().await?;
        articles.sort_by_key(|article| std::cmp::Reverse(article.written()));
        Ok(articles
            .iter()
            .map(|article| ArticleLine {
                id: article.id(),
                form: article.form(),
                versions: article
                    .versions()
                    .iter()
                    .map(|version| LineVersion {
                        language: version.language(),
                        title: version.draft().title().to_owned(),
                        published: published(version),
                        changed: version.has_unpublished_changes(),
                    })
                    .collect(),
                topics: article.topics().to_vec(),
                featured: article.is_featured(),
                written: article.written(),
                place: article.shelf().place(),
                deleted_at: article.shelf().deleted_at(),
            })
            .collect())
    }
}

impl<R: ArticleRepository + TopicRepository> QueryHandler<EditArticle> for BlogQueryHandler<R> {
    type Output = Option<EditableArticle>;
    type Error = BlogError;

    async fn handle(&self, query: EditArticle) -> Result<Option<EditableArticle>, BlogError> {
        query.actor.require(Grant::Owner)?;

        let Some(article) = self.blog.find(query.id).await? else {
            return Ok(None);
        };

        Ok(Some(EditableArticle {
            id: article.id(),
            form: article.form(),
            versions: article
                .versions()
                .iter()
                .map(|version| EditableVersion {
                    language: version.language(),
                    slug: version.slug().clone(),
                    title: version.draft().title().to_owned(),
                    summary: version.draft().summary().to_owned(),
                    body: version.draft().body().clone(),
                    published: published(version),
                    changed: version.has_unpublished_changes(),
                    written: version.written(),
                })
                .collect(),
            topics: article.topics().to_vec(),
            featured: article.is_featured(),
            place: article.shelf().place(),
        }))
    }
}

impl<R: ArticleRepository + TopicRepository> QueryHandler<OwnerTopics> for BlogQueryHandler<R> {
    type Output = Vec<OwnerTopic>;
    type Error = BlogError;

    async fn handle(&self, query: OwnerTopics) -> Result<Vec<OwnerTopic>, BlogError> {
        query.actor.require(Grant::Owner)?;
        let articles = self.blog.all().await?;
        Ok(self
            .blog
            .topics()
            .await?
            .into_iter()
            .map(|topic| OwnerTopic {
                articles: articles
                    .iter()
                    .filter(|article| {
                        article.shelf().place() != Place::Trashed
                            && article.topics().contains(topic.slug())
                    })
                    .count(),
                names: topic
                    .names()
                    .map(|(language, name)| (language, name.to_owned()))
                    .collect(),
                slug: topic.slug().clone(),
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use blog_domain::Language;

    use super::*;
    use crate::testing::{blog, owner};

    #[tokio::test]
    async fn the_owner_sees_every_article_and_where_it_stands() {
        let handler = BlogQueryHandler::new(blog().await);

        let lines = handler
            .handle(OwnerArticles { actor: owner() })
            .await
            .expect("listed");
        let refused = handler
            .handle(OwnerArticles {
                actor: Actor::Visitor,
            })
            .await;

        assert_eq!(lines.len(), 3);
        let draft = lines
            .iter()
            .find(|line| line.versions[0].title == "Brouillon")
            .expect("the draft");
        assert!(draft.versions[0].published.is_none());
        assert!(draft.versions[0].changed);
        assert!(matches!(refused, Err(BlogError::Denied(_))));
    }

    #[tokio::test]
    async fn an_article_opens_with_its_drafts() {
        let blog = blog().await;
        let handler = BlogQueryHandler::new(std::sync::Arc::clone(&blog));
        let id = blog
            .find_by_slug(Language::French, &"le-cache".parse().expect("a slug"))
            .await
            .expect("read")
            .expect("found")
            .id();

        let article = handler
            .handle(EditArticle { actor: owner(), id })
            .await
            .expect("read")
            .expect("found");

        assert_eq!(article.versions.len(), 2);
        assert!(!article.versions[0].changed);
    }
}
