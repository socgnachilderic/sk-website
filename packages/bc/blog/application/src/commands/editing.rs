//! The owner writes: a new article, its drafts in each language, and what
//! readers get of them.

use std::sync::Arc;

use blog_domain::{
    Article, ArticleRepository, Block, Document, Draft, Form, Language, Slug, TopicRepository,
    Version,
};
use chrono::{DateTime, Utc};
use sk_document::FigureCheck;
use sk_kernel::{Actor, CommandHandler, Grant};
use uuid::Uuid;

use crate::BlogError;

/// Starts an article, or a workshop, in `language`, as a draft with a title
/// only.
#[derive(Debug, Clone)]
pub struct CreateArticle {
    pub actor: Actor,
    pub form: Form,
    pub language: Language,
    pub title: String,
}

/// Saves the draft of an article in `language`, adding the translation when
/// it was not told in it. Readers keep what was published.
#[derive(Debug, Clone)]
pub struct WriteDraft {
    pub actor: Actor,
    pub id: Uuid,
    pub language: Language,
    /// The address chosen by the owner. `None` makes one from the title
    /// while the version was never published, and keeps it afterwards, so
    /// links to it never break.
    pub slug: Option<Slug>,
    pub title: String,
    pub summary: String,
    pub body: Document,
}

/// Hands readers the draft of an article in `language`.
#[derive(Debug, Clone)]
pub struct PublishVersion {
    pub actor: Actor,
    pub id: Uuid,
    pub language: Language,
}

/// Takes an article in `language` back from readers; its draft stays.
#[derive(Debug, Clone)]
pub struct UnpublishVersion {
    pub actor: Actor,
    pub id: Uuid,
    pub language: Language,
}

/// What saving a draft settled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Written {
    pub slug: Slug,
    pub at: DateTime<Utc>,
}

#[derive(Debug)]
pub struct BlogCommandHandler<R> {
    pub(super) blog: Arc<R>,
    /// Whether readers can be given a text's formulas and figures.
    figures: Arc<dyn FigureCheck>,
}

impl<R> BlogCommandHandler<R> {
    pub fn new(blog: Arc<R>, figures: Arc<dyn FigureCheck>) -> Self {
        Self { blog, figures }
    }
}

/// The title of `article` in `language`, or its own.
fn title_in(article: &Article, language: Language) -> String {
    article
        .version(language)
        .map_or(article.title(), |version| version.draft().title())
        .to_owned()
}

/// A document with nothing in it yet: one empty paragraph to write in.
fn blank() -> Document {
    Document::new(vec![Block::Paragraph {
        children: Vec::new(),
    }])
    .expect("an empty paragraph is a document")
}

impl<R: ArticleRepository + TopicRepository> BlogCommandHandler<R> {
    pub(super) async fn article(&self, id: Uuid) -> Result<Article, BlogError> {
        self.blog
            .find(id)
            .await?
            .ok_or(BlogError::UnknownArticle(id))
    }

    /// The article, when its text may change: not while it is in the trash.
    pub(super) async fn editable(&self, id: Uuid) -> Result<Article, BlogError> {
        let article = self.article(id).await?;
        article.check_editable()?;
        Ok(article)
    }

    /// `wanted` when no other article holds it in `language`.
    async fn free(&self, language: Language, wanted: Slug, id: Uuid) -> Result<bool, BlogError> {
        Ok(self
            .blog
            .find_by_slug(language, &wanted)
            .await?
            .is_none_or(|holder| holder.id() == id))
    }

    /// The slug made from `title`, numbered past those other articles hold.
    async fn slug_for(&self, language: Language, title: &str, id: Uuid) -> Result<Slug, BlogError> {
        let base =
            Slug::from_title(title).unwrap_or_else(|| "article".parse().expect("a valid slug"));
        let mut candidate = base.clone();
        let mut n = 1;

        while !self.free(language, candidate.clone(), id).await? {
            n += 1;
            candidate = base.numbered(n);
        }

        Ok(candidate)
    }
}

impl<R: ArticleRepository + TopicRepository> CommandHandler<CreateArticle>
    for BlogCommandHandler<R>
{
    type Output = Uuid;
    type Error = BlogError;

    async fn handle(&self, command: CreateArticle) -> Result<Uuid, BlogError> {
        command.actor.require(Grant::Owner)?;
        let draft = Draft::new(&command.title, "", blank())?;
        let id = Uuid::new_v4();
        let slug = self.slug_for(command.language, draft.title(), id).await?;
        let article = Article::new(id, Version::new(command.language, slug, draft, Utc::now()))
            .told_as(command.form);
        self.blog.save(&article).await?;
        Ok(id)
    }
}

impl<R: ArticleRepository + TopicRepository> CommandHandler<WriteDraft> for BlogCommandHandler<R> {
    type Output = Written;
    type Error = BlogError;

    async fn handle(&self, command: WriteDraft) -> Result<Written, BlogError> {
        command.actor.require(Grant::Owner)?;
        let mut article = self.editable(command.id).await?;
        let draft = Draft::new(&command.title, &command.summary, command.body)?;

        let slug = match command.slug {
            Some(wanted) => {
                if !self
                    .free(command.language, wanted.clone(), article.id())
                    .await?
                {
                    return Err(BlogError::SlugTaken {
                        language: command.language,
                        slug: wanted,
                    });
                }

                wanted
            }
            None => match article.version(command.language) {
                Some(version) if version.publication().is_some() => version.slug().clone(),
                _ => {
                    self.slug_for(command.language, draft.title(), article.id())
                        .await?
                }
            },
        };

        let at = Utc::now();
        article.write(command.language, slug.clone(), draft, at);
        self.blog.save(&article).await?;
        Ok(Written { slug, at })
    }
}

impl<R: ArticleRepository + TopicRepository> CommandHandler<PublishVersion>
    for BlogCommandHandler<R>
{
    type Output = String;
    type Error = BlogError;

    /// Answers the title of the version.
    async fn handle(&self, command: PublishVersion) -> Result<String, BlogError> {
        command.actor.require(Grant::Owner)?;
        let mut article = self.editable(command.id).await?;

        if let Some(version) = article.version(command.language) {
            self.figures.check(version.draft().body())?;
        }

        article.publish(command.language, Utc::now())?;
        self.blog.save(&article).await?;
        Ok(title_in(&article, command.language))
    }
}

impl<R: ArticleRepository + TopicRepository> CommandHandler<UnpublishVersion>
    for BlogCommandHandler<R>
{
    type Output = String;
    type Error = BlogError;

    /// Answers the title of the version.
    async fn handle(&self, command: UnpublishVersion) -> Result<String, BlogError> {
        command.actor.require(Grant::Owner)?;
        let mut article = self.editable(command.id).await?;
        article.unpublish(command.language)?;
        self.blog.save(&article).await?;
        Ok(title_in(&article, command.language))
    }
}

#[cfg(test)]
mod tests {
    use blog_domain::Inline;

    use sk_document::FigureProblem;

    use super::*;
    use crate::testing::{InMemoryBlog, blog, owner, slug};

    fn body(text: &str) -> Document {
        Document::new(vec![Block::Paragraph {
            children: vec![Inline::Text {
                text: text.to_owned(),
            }],
        }])
        .expect("a document")
    }

    fn write(id: Uuid, language: Language, title: &str, at: Option<&str>) -> WriteDraft {
        WriteDraft {
            actor: owner(),
            id,
            language,
            slug: at.map(slug),
            title: title.to_owned(),
            summary: String::new(),
            body: body("Text."),
        }
    }

    #[tokio::test]
    async fn only_the_owner_writes() {
        let handler = BlogCommandHandler::new(
            Arc::new(InMemoryBlog::default()),
            Arc::new(sk_document::Unchecked),
        );

        let refused = handler
            .handle(CreateArticle {
                actor: Actor::Visitor,
                form: Form::Article,
                language: Language::French,
                title: "Titre".to_owned(),
            })
            .await;

        assert!(matches!(refused, Err(BlogError::Denied(_))));
    }

    #[tokio::test]
    async fn a_new_article_gets_a_free_address_from_its_title() {
        let blog = blog().await;
        let handler = BlogCommandHandler::new(Arc::clone(&blog), Arc::new(sk_document::Unchecked));

        let id = handler
            .handle(CreateArticle {
                actor: owner(),
                form: Form::Article,
                language: Language::French,
                title: "Le cache".to_owned(),
            })
            .await
            .expect("created");

        let article = blog.find(id).await.expect("read").expect("saved");
        let version = article.version(Language::French).expect("french");
        assert_eq!(version.slug().as_str(), "le-cache-2");
        assert!(version.publication().is_none());
    }

    #[tokio::test]
    async fn a_draft_and_its_translation_stay_private_until_published() {
        let blog = Arc::new(InMemoryBlog::default());
        let handler = BlogCommandHandler::new(Arc::clone(&blog), Arc::new(sk_document::Unchecked));
        let id = handler
            .handle(CreateArticle {
                actor: owner(),
                form: Form::Article,
                language: Language::French,
                title: "Premier".to_owned(),
            })
            .await
            .expect("created");

        let written = handler
            .handle(write(id, Language::English, "First steps", None))
            .await
            .expect("translated");
        handler
            .handle(PublishVersion {
                actor: owner(),
                id,
                language: Language::English,
            })
            .await
            .expect("published");
        let renamed = handler
            .handle(write(id, Language::English, "First steps, revised", None))
            .await
            .expect("renamed");

        let retitled = handler
            .handle(write(id, Language::French, "Deuxième essai", None))
            .await
            .expect("retitled");

        let article = blog.find(id).await.expect("read").expect("saved");
        assert_eq!(written.slug.as_str(), "first-steps");
        // Published, the address stays; never published, it follows the title.
        assert_eq!(renamed.slug.as_str(), "first-steps");
        assert_eq!(retitled.slug.as_str(), "deuxieme-essai");
        assert!(
            article
                .version(Language::French)
                .and_then(Version::publication)
                .is_none()
        );
        assert!(
            article
                .version(Language::English)
                .and_then(Version::publication)
                .is_some()
        );
    }

    #[tokio::test]
    async fn an_address_another_article_holds_is_refused() {
        let blog = blog().await;
        let handler = BlogCommandHandler::new(Arc::clone(&blog), Arc::new(sk_document::Unchecked));
        let id = handler
            .handle(CreateArticle {
                actor: owner(),
                form: Form::Article,
                language: Language::French,
                title: "Autre".to_owned(),
            })
            .await
            .expect("created");

        let taken = handler
            .handle(write(id, Language::French, "Autre", Some("le-cache")))
            .await;

        assert!(matches!(taken, Err(BlogError::SlugTaken { .. })));
    }

    /// Finds every document too heavy for readers.
    #[derive(Debug)]
    struct Heavy;

    impl FigureCheck for Heavy {
        fn check(&self, _document: &Document) -> Result<(), FigureProblem> {
            Err(FigureProblem::TooHeavy { weight: 300_000 })
        }
    }

    #[tokio::test]
    async fn a_figure_too_heavy_keeps_the_article_a_draft() {
        let blog = Arc::new(InMemoryBlog::default());
        let handler = BlogCommandHandler::new(Arc::clone(&blog), Arc::new(Heavy));
        let id = handler
            .handle(CreateArticle {
                actor: owner(),
                form: Form::Article,
                language: Language::French,
                title: "Un schéma".to_owned(),
            })
            .await
            .expect("created");

        let refused = handler
            .handle(PublishVersion {
                actor: owner(),
                id,
                language: Language::French,
            })
            .await;

        assert!(matches!(refused, Err(BlogError::Figure(_))));
        let article = blog.find(id).await.expect("read").expect("found");
        assert!(
            article
                .version(Language::French)
                .expect("told")
                .publication()
                .is_none()
        );
    }
}
