//! The owner files articles: under the topics they manage, on the home
//! page or not, or away for good.

use blog_domain::{ArticleRepository, Language, Slug, Topic, TopicRepository};
use sk_kernel::{Actor, CommandHandler, Grant};
use uuid::Uuid;

use super::BlogCommandHandler;
use crate::BlogError;

/// Files an article under `topics`, in that order, in place of its own.
#[derive(Debug, Clone)]
pub struct FileArticle {
    pub actor: Actor,
    pub id: Uuid,
    pub topics: Vec<Slug>,
}

/// Puts an article forward on the home page, or stops doing so.
#[derive(Debug, Clone)]
pub struct FeatureArticle {
    pub actor: Actor,
    pub id: Uuid,
    pub featured: bool,
}

/// Forgets an article, every language of it.
#[derive(Debug, Clone)]
pub struct DeleteArticle {
    pub actor: Actor,
    pub id: Uuid,
}

/// Names a topic in every language: a new one when `slug` is `None` (its
/// slug made from its English name, so the address reads the same in both
/// languages), else the one at `slug`, renamed.
#[derive(Debug, Clone)]
pub struct NameTopic {
    pub actor: Actor,
    pub slug: Option<Slug>,
    pub names: Vec<(Language, String)>,
}

/// Forgets a topic; the articles filed under it keep their others.
#[derive(Debug, Clone)]
pub struct RemoveTopic {
    pub actor: Actor,
    pub slug: Slug,
}

impl<R: ArticleRepository + TopicRepository> CommandHandler<FileArticle> for BlogCommandHandler<R> {
    type Output = ();
    type Error = BlogError;

    async fn handle(&self, command: FileArticle) -> Result<(), BlogError> {
        command.actor.require(Grant::Owner)?;
        let known = self.blog.topics().await?;
        if let Some(unknown) = command
            .topics
            .iter()
            .find(|slug| !known.iter().any(|topic| topic.slug() == *slug))
        {
            return Err(BlogError::UnknownTopic(unknown.clone()));
        }
        let mut article = self.article(command.id).await?;
        article.file_under(command.topics)?;
        self.blog.save(&article).await?;
        Ok(())
    }
}

impl<R: ArticleRepository + TopicRepository> CommandHandler<FeatureArticle>
    for BlogCommandHandler<R>
{
    type Output = ();
    type Error = BlogError;

    async fn handle(&self, command: FeatureArticle) -> Result<(), BlogError> {
        command.actor.require(Grant::Owner)?;
        let mut article = self.article(command.id).await?;
        article.feature(command.featured);
        self.blog.save(&article).await?;
        Ok(())
    }
}

impl<R: ArticleRepository + TopicRepository> CommandHandler<DeleteArticle>
    for BlogCommandHandler<R>
{
    type Output = ();
    type Error = BlogError;

    async fn handle(&self, command: DeleteArticle) -> Result<(), BlogError> {
        command.actor.require(Grant::Owner)?;
        self.blog.delete(command.id).await?;
        Ok(())
    }
}

impl<R: ArticleRepository + TopicRepository> CommandHandler<NameTopic> for BlogCommandHandler<R> {
    type Output = Slug;
    type Error = BlogError;

    async fn handle(&self, command: NameTopic) -> Result<Slug, BlogError> {
        command.actor.require(Grant::Owner)?;
        let known = self.blog.topics().await?;
        let held = |slug: &Slug| known.iter().any(|topic| topic.slug() == slug);
        let slug = match command.slug {
            Some(slug) if held(&slug) => slug,
            Some(slug) => return Err(BlogError::UnknownTopic(slug)),
            None => {
                let english = command
                    .names
                    .iter()
                    .find(|(language, _)| *language == Language::English)
                    .map(|(_, name)| name.as_str())
                    .unwrap_or_default();
                let slug = Slug::from_title(english).ok_or(BlogError::UnnamedTopic)?;
                if held(&slug) {
                    return Err(BlogError::TopicTaken(slug));
                }
                slug
            }
        };
        let topic = Topic::new(slug.clone(), command.names)?;
        self.blog.save_topic(&topic).await?;
        Ok(slug)
    }
}

impl<R: ArticleRepository + TopicRepository> CommandHandler<RemoveTopic> for BlogCommandHandler<R> {
    type Output = ();
    type Error = BlogError;

    async fn handle(&self, command: RemoveTopic) -> Result<(), BlogError> {
        command.actor.require(Grant::Owner)?;
        self.blog.delete_topic(&command.slug).await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use sk_kernel::QueryHandler;

    use super::*;
    use crate::queries::{BlogQueryHandler, OwnerArticles, OwnerTopics};
    use crate::testing::{blog, owner, slug};

    fn names(french: &str, english: &str) -> Vec<(Language, String)> {
        vec![
            (Language::French, french.to_owned()),
            (Language::English, english.to_owned()),
        ]
    }

    async fn first_id(blog: &Arc<crate::testing::InMemoryBlog>) -> Uuid {
        blog.find_by_slug(Language::French, &slug("le-cache"))
            .await
            .expect("read")
            .expect("found")
            .id()
    }

    #[tokio::test]
    async fn an_article_is_filed_under_known_topics_only() {
        let blog = blog().await;
        let handler = BlogCommandHandler::new(Arc::clone(&blog));
        let id = first_id(&blog).await;

        handler
            .handle(FileArticle {
                actor: owner(),
                id,
                topics: vec![slug("rust")],
            })
            .await
            .expect("filed");
        let unknown = handler
            .handle(FileArticle {
                actor: owner(),
                id,
                topics: vec![slug("go")],
            })
            .await;
        let twice = handler
            .handle(FileArticle {
                actor: owner(),
                id,
                topics: vec![slug("rust"), slug("rust")],
            })
            .await;

        let article = blog.find(id).await.expect("read").expect("found");
        assert_eq!(article.topics(), [slug("rust")]);
        assert!(matches!(unknown, Err(BlogError::UnknownTopic(_))));
        assert!(matches!(twice, Err(BlogError::Invalid(_))));
    }

    #[tokio::test]
    async fn only_the_owner_files_features_and_deletes() {
        let blog = blog().await;
        let handler = BlogCommandHandler::new(Arc::clone(&blog));
        let id = first_id(&blog).await;

        let feature = handler
            .handle(FeatureArticle {
                actor: Actor::Visitor,
                id,
                featured: false,
            })
            .await;
        let delete = handler
            .handle(DeleteArticle {
                actor: Actor::Visitor,
                id,
            })
            .await;
        let name = handler
            .handle(NameTopic {
                actor: Actor::Visitor,
                slug: None,
                names: names("Données", "Data"),
            })
            .await;

        assert!(matches!(feature, Err(BlogError::Denied(_))));
        assert!(matches!(delete, Err(BlogError::Denied(_))));
        assert!(matches!(name, Err(BlogError::Denied(_))));
        assert!(blog.find(id).await.expect("read").is_some());
    }

    #[tokio::test]
    async fn an_article_leaves_the_home_page_then_goes_for_good() {
        let blog = blog().await;
        let handler = BlogCommandHandler::new(Arc::clone(&blog));
        let id = first_id(&blog).await;

        handler
            .handle(FeatureArticle {
                actor: owner(),
                id,
                featured: false,
            })
            .await
            .expect("changed");
        assert!(
            !blog
                .find(id)
                .await
                .expect("read")
                .expect("found")
                .is_featured()
        );

        handler
            .handle(DeleteArticle { actor: owner(), id })
            .await
            .expect("deleted");
        assert!(blog.find(id).await.expect("read").is_none());
    }

    #[tokio::test]
    async fn a_topic_is_named_renamed_and_removed() {
        let blog = blog().await;
        let handler = BlogCommandHandler::new(Arc::clone(&blog));
        let queries = BlogQueryHandler::new(Arc::clone(&blog));

        let made = handler
            .handle(NameTopic {
                actor: owner(),
                slug: None,
                names: names("Données", "Data stores"),
            })
            .await
            .expect("named");
        let again = handler
            .handle(NameTopic {
                actor: owner(),
                slug: None,
                names: names("Stockage", "Data stores"),
            })
            .await;
        handler
            .handle(NameTopic {
                actor: owner(),
                slug: Some(made.clone()),
                names: names("Bases de données", "Databases"),
            })
            .await
            .expect("renamed");
        let half_named = handler
            .handle(NameTopic {
                actor: owner(),
                slug: None,
                names: vec![(Language::English, "Testing".to_owned())],
            })
            .await;

        assert_eq!(made, slug("data-stores"));
        assert!(matches!(again, Err(BlogError::TopicTaken(_))));
        assert!(matches!(half_named, Err(BlogError::Invalid(_))));
        let topics = queries
            .handle(OwnerTopics { actor: owner() })
            .await
            .expect("listed");
        let renamed = topics
            .iter()
            .find(|topic| topic.slug == made)
            .expect("the new topic");
        assert_eq!(renamed.name(Language::French), "Bases de données");
        assert_eq!(renamed.articles, 0);

        handler
            .handle(RemoveTopic {
                actor: owner(),
                slug: slug("architecture"),
            })
            .await
            .expect("removed");
        let lines = queries
            .handle(OwnerArticles { actor: owner() })
            .await
            .expect("listed");
        assert!(
            lines
                .iter()
                .all(|line| !line.topics.contains(&slug("architecture")))
        );
    }
}
