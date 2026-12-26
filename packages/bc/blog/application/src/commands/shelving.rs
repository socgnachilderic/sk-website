//! Putting articles away: the archive keeps them off the site and out of the
//! way, the trash keeps them [`Shelf::TRASH_DAYS`] days before deleting them
//! for good. Each move answers the article's title, which the journal keeps.

use blog_domain::{Article, ArticleRepository, Form, TopicRepository};
use chrono::{DateTime, Utc};
use sk_kernel::{Actor, CommandHandler, Grant, Place};
use uuid::Uuid;

use super::BlogCommandHandler;
use crate::BlogError;

/// Takes an article off the site, publications kept, and out of the list.
#[derive(Debug, Clone)]
pub struct ArchiveArticle {
    pub actor: Actor,
    pub id: Uuid,
}

/// Brings an archived article back: readers get what was published again.
#[derive(Debug, Clone)]
pub struct UnarchiveArticle {
    pub actor: Actor,
    pub id: Uuid,
}

/// Sends an article to the trash.
#[derive(Debug, Clone)]
pub struct TrashArticle {
    pub actor: Actor,
    pub id: Uuid,
}

/// Takes an article out of the trash, back where it was.
#[derive(Debug, Clone)]
pub struct RestoreArticle {
    pub actor: Actor,
    pub id: Uuid,
}

/// Deletes an article for good: only from the trash.
#[derive(Debug, Clone)]
pub struct DeleteArticle {
    pub actor: Actor,
    pub id: Uuid,
}

/// Deletes for good every article in the trash; answers their titles.
#[derive(Debug, Clone)]
pub struct EmptyTrash {
    pub actor: Actor,
    /// The list being emptied: the other keeps its trash.
    pub form: Form,
}

/// Deletes the articles whose time in the trash is over at `now`; answers
/// their titles. The site runs it by itself, as nobody in particular.
#[derive(Debug, Clone)]
pub struct PurgeTrash {
    pub now: DateTime<Utc>,
}

impl<R: ArticleRepository + TopicRepository> BlogCommandHandler<R> {
    /// Moves an article on its shelf, for the owner, and answers its title.
    async fn shelve(
        &self,
        actor: &Actor,
        id: Uuid,
        moved: impl FnOnce(&mut Article) -> Result<(), BlogError>,
    ) -> Result<String, BlogError> {
        actor.require(Grant::Owner)?;
        let mut article = self.article(id).await?;
        moved(&mut article)?;
        self.blog.save(&article).await?;
        Ok(article.title().to_owned())
    }

    /// Deletes for good the articles of the trash `due` picks.
    async fn purge(&self, due: impl Fn(&Article) -> bool) -> Result<Vec<String>, BlogError> {
        let mut titles = Vec::new();

        for article in self.blog.all().await? {
            if article.shelf().place() == Place::Trashed && due(&article) {
                self.blog.delete(article.id()).await?;
                titles.push(article.title().to_owned());
            }
        }

        Ok(titles)
    }
}

impl<R: ArticleRepository + TopicRepository> CommandHandler<ArchiveArticle>
    for BlogCommandHandler<R>
{
    type Output = String;
    type Error = BlogError;

    async fn handle(&self, command: ArchiveArticle) -> Result<String, BlogError> {
        self.shelve(&command.actor, command.id, |article| {
            Ok(article.archive(Utc::now())?)
        })
        .await
    }
}

impl<R: ArticleRepository + TopicRepository> CommandHandler<UnarchiveArticle>
    for BlogCommandHandler<R>
{
    type Output = String;
    type Error = BlogError;

    async fn handle(&self, command: UnarchiveArticle) -> Result<String, BlogError> {
        self.shelve(&command.actor, command.id, |article| {
            Ok(article.unarchive()?)
        })
        .await
    }
}

impl<R: ArticleRepository + TopicRepository> CommandHandler<TrashArticle>
    for BlogCommandHandler<R>
{
    type Output = String;
    type Error = BlogError;

    async fn handle(&self, command: TrashArticle) -> Result<String, BlogError> {
        self.shelve(&command.actor, command.id, |article| {
            article.trash(Utc::now());
            Ok(())
        })
        .await
    }
}

impl<R: ArticleRepository + TopicRepository> CommandHandler<RestoreArticle>
    for BlogCommandHandler<R>
{
    type Output = String;
    type Error = BlogError;

    async fn handle(&self, command: RestoreArticle) -> Result<String, BlogError> {
        self.shelve(&command.actor, command.id, |article| {
            Ok(article.take_out_of_trash()?)
        })
        .await
    }
}

impl<R: ArticleRepository + TopicRepository> CommandHandler<DeleteArticle>
    for BlogCommandHandler<R>
{
    type Output = String;
    type Error = BlogError;

    async fn handle(&self, command: DeleteArticle) -> Result<String, BlogError> {
        command.actor.require(Grant::Owner)?;
        let article = self.article(command.id).await?;
        article
            .shelf()
            .check_deletable()
            .map_err(blog_domain::ValidationError::from)?;
        self.blog.delete(article.id()).await?;
        Ok(article.title().to_owned())
    }
}

impl<R: ArticleRepository + TopicRepository> CommandHandler<EmptyTrash> for BlogCommandHandler<R> {
    type Output = Vec<String>;
    type Error = BlogError;

    async fn handle(&self, command: EmptyTrash) -> Result<Vec<String>, BlogError> {
        command.actor.require(Grant::Owner)?;
        self.purge(|article| article.form() == command.form).await
    }
}

impl<R: ArticleRepository + TopicRepository> CommandHandler<PurgeTrash> for BlogCommandHandler<R> {
    type Output = Vec<String>;
    type Error = BlogError;

    async fn handle(&self, command: PurgeTrash) -> Result<Vec<String>, BlogError> {
        self.purge(|article| article.shelf().is_due(command.now))
            .await
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use blog_domain::Language;
    use chrono::Duration;
    use sk_kernel::{QueryHandler, Shelf};

    use super::*;
    use crate::commands::{CreateArticle, PublishVersion};
    use crate::queries::{BlogQueryHandler, ListArticles, OwnerArticles};
    use crate::testing::{InMemoryBlog, blog, owner, slug};

    async fn le_cache(blog: &Arc<InMemoryBlog>) -> Uuid {
        blog.find_by_slug(Language::French, &slug("le-cache"))
            .await
            .expect("read")
            .expect("the article")
            .id()
    }

    async fn read(blog: &Arc<InMemoryBlog>) -> usize {
        BlogQueryHandler::new(blog.clone())
            .handle(ListArticles {
                actor: Actor::Visitor,
                language: Language::French,
                form: Form::Article,
                topic: None,
            })
            .await
            .expect("listed")
            .articles
            .len()
    }

    #[tokio::test]
    async fn emptying_the_articles_trash_leaves_the_workshops() {
        let blog = blog().await;
        let handler = BlogCommandHandler::new(blog.clone(), Arc::new(sk_document::Unchecked));
        let workshop = handler
            .handle(CreateArticle {
                actor: owner(),
                form: Form::Workshop,
                language: Language::French,
                title: "Un serveur en Rust".to_owned(),
            })
            .await
            .expect("started");

        for id in [workshop, le_cache(&blog).await] {
            handler
                .handle(TrashArticle { actor: owner(), id })
                .await
                .expect("trashed");
        }

        let empty = async |form| {
            handler
                .handle(EmptyTrash {
                    actor: owner(),
                    form,
                })
                .await
                .expect("emptied")
        };
        assert_eq!(empty(Form::Article).await, ["Le cache"]);
        assert_eq!(empty(Form::Workshop).await, ["Un serveur en Rust"]);
    }

    #[tokio::test]
    async fn archived_or_in_the_trash_an_article_leaves_the_site_and_comes_back() {
        let blog = blog().await;
        let handler = BlogCommandHandler::new(blog.clone(), Arc::new(sk_document::Unchecked));
        let id = le_cache(&blog).await;
        let on_site = read(&blog).await;

        let title = handler
            .handle(ArchiveArticle { actor: owner(), id })
            .await
            .expect("archived");
        assert_eq!(title, "Le cache");
        assert_eq!(read(&blog).await, on_site - 1);
        handler
            .handle(TrashArticle { actor: owner(), id })
            .await
            .expect("trashed");
        assert!(
            handler
                .handle(PublishVersion {
                    actor: owner(),
                    id,
                    language: Language::French,
                })
                .await
                .is_err(),
            "what is in the trash is left alone"
        );

        handler
            .handle(RestoreArticle { actor: owner(), id })
            .await
            .expect("restored");
        assert_eq!(read(&blog).await, on_site - 1, "back in the archive");
        handler
            .handle(UnarchiveArticle { actor: owner(), id })
            .await
            .expect("unarchived");
        assert_eq!(read(&blog).await, on_site);
    }

    #[tokio::test]
    async fn only_the_trash_deletes_for_good() {
        let blog = blog().await;
        let handler = BlogCommandHandler::new(blog.clone(), Arc::new(sk_document::Unchecked));
        let id = le_cache(&blog).await;

        assert!(
            handler
                .handle(DeleteArticle { actor: owner(), id })
                .await
                .is_err()
        );
        assert!(
            handler
                .handle(TrashArticle {
                    actor: Actor::Visitor,
                    id
                })
                .await
                .is_err()
        );
        handler
            .handle(TrashArticle { actor: owner(), id })
            .await
            .expect("trashed");
        let title = handler
            .handle(DeleteArticle { actor: owner(), id })
            .await
            .expect("deleted");

        assert_eq!(title, "Le cache");
        assert!(blog.find(id).await.expect("read").is_none());
    }

    #[tokio::test]
    async fn the_trash_deletes_what_it_held_thirty_days() {
        let blog = blog().await;
        let handler = BlogCommandHandler::new(blog.clone(), Arc::new(sk_document::Unchecked));
        let id = le_cache(&blog).await;
        handler
            .handle(TrashArticle { actor: owner(), id })
            .await
            .expect("trashed");
        let before = BlogQueryHandler::new(blog.clone())
            .handle(OwnerArticles { actor: owner() })
            .await
            .expect("listed")
            .len();

        let early = handler
            .handle(PurgeTrash {
                now: Utc::now() + Duration::days(Shelf::TRASH_DAYS - 1),
            })
            .await
            .expect("purged");
        let due = handler
            .handle(PurgeTrash {
                now: Utc::now() + Duration::days(Shelf::TRASH_DAYS),
            })
            .await
            .expect("purged");

        assert_eq!(early, Vec::<String>::new());
        assert_eq!(due, ["Le cache"]);
        let after = BlogQueryHandler::new(blog.clone())
            .handle(OwnerArticles { actor: owner() })
            .await
            .expect("listed")
            .len();
        assert_eq!(after, before - 1);
    }
}
