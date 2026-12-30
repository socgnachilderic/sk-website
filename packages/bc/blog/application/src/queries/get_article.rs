use blog_domain::{ArticleRepository, Form, Language, Slug, TopicRepository};
use sk_kernel::{Actor, QueryHandler};

use super::{BlogQueryHandler, Shown, topics_of};
use crate::{ArticleDto, ArticleLookup, BlogError};

/// The writing of a `form` at `slug` for a reader of `language`: an article's
/// address never leads to a workshop.
#[derive(Debug, Clone)]
pub struct GetArticle {
    pub actor: Actor,
    pub language: Language,
    pub form: Form,
    pub slug: Slug,
}

impl<R: ArticleRepository + TopicRepository> QueryHandler<GetArticle> for BlogQueryHandler<R> {
    type Output = ArticleLookup;
    type Error = BlogError;

    async fn handle(&self, query: GetArticle) -> Result<ArticleLookup, BlogError> {
        let shown_here = self
            .blog
            .find_by_slug(query.language, &query.slug)
            .await?
            .filter(|article| {
                article.is_on_site()
                    && article.form() == query.form
                    && article
                        .version(query.language)
                        .is_some_and(|version| Shown::of(version, &query.actor).is_some())
            });

        if let Some(article) = shown_here {
            let topics = self.blog.topics().await?;

            let Some(shown) = article
                .version(query.language)
                .and_then(|version| Shown::of(version, &query.actor))
            else {
                return Ok(ArticleLookup::Missing);
            };

            let translations = article
                .versions()
                .iter()
                .filter(|version| version.language() != query.language)
                .filter(|version| Shown::of(version, &query.actor).is_some())
                .map(|version| (version.language(), version.slug().clone()))
                .collect();
            return Ok(ArticleLookup::Found(Box::new(ArticleDto {
                id: article.id(),
                form: article.form(),
                language: query.language,
                slug: query.slug,
                title: shown.text.title().to_owned(),
                summary: shown.text.summary().to_owned(),
                // The sections kept from this reader are never handed out.
                body: shown.text.body().seen_by(&query.actor),
                published: shown.published,
                revised: shown.revised,
                topics: topics_of(&article, &topics, query.language),
                translations,
                draft: shown.draft,
            })));
        }

        // The address may name the article in another language, as when a
        // reader switches language on an article not told in theirs.
        for language in Language::ALL
            .into_iter()
            .filter(|other| *other != query.language)
        {
            let Some(article) = self
                .blog
                .find_by_slug(language, &query.slug)
                .await?
                .filter(|article| article.is_on_site() && article.form() == query.form)
            else {
                continue;
            };

            if article
                .version(query.language)
                .is_some_and(|version| Shown::of(version, &query.actor).is_some())
            {
                // Told in the reader's language too, at another address.
                let version = article.version(query.language).expect("checked above");
                return Ok(ArticleLookup::Elsewhere {
                    language: query.language,
                    slug: version.slug().clone(),
                    title: Shown::of(version, &query.actor)
                        .map(|shown| shown.text.title().to_owned())
                        .unwrap_or_default(),
                });
            }

            if let Some(shown) = article
                .version(language)
                .and_then(|version| Shown::of(version, &query.actor))
            {
                return Ok(ArticleLookup::Elsewhere {
                    language,
                    slug: query.slug,
                    title: shown.text.title().to_owned(),
                });
            }
        }

        Ok(ArticleLookup::Missing)
    }
}

#[cfg(test)]
mod tests {
    use blog_domain::{Article, Draft, Publication, Version};
    use chrono::Utc;
    use sk_document::{Block, Document};
    use sk_kernel::{Grant, Visibility};
    use uuid::Uuid;

    use super::*;
    use crate::testing::{blog, owner, slug};

    fn get(actor: Actor, language: Language, at: &str) -> GetArticle {
        GetArticle {
            actor,
            language,
            form: Form::Article,
            slug: slug(at),
        }
    }

    #[tokio::test]
    async fn a_published_article_links_to_its_translation() {
        let handler = BlogQueryHandler::new(blog().await);

        let ArticleLookup::Found(article) = handler
            .handle(get(Actor::Visitor, Language::French, "le-cache"))
            .await
            .expect("read")
        else {
            panic!("the article is published");
        };

        assert_eq!(article.title, "Le cache");
        assert_eq!(article.translations, [(Language::English, slug("caching"))]);
        assert!(!article.draft);
    }

    #[tokio::test]
    async fn a_draft_is_missing_for_everyone_but_the_owner() {
        let handler = BlogQueryHandler::new(blog().await);

        let visitor = handler
            .handle(get(Actor::Visitor, Language::French, "brouillon"))
            .await
            .expect("read");
        let owner = handler
            .handle(get(owner(), Language::French, "brouillon"))
            .await
            .expect("read");

        assert_eq!(visitor, ArticleLookup::Missing);
        assert!(matches!(owner, ArticleLookup::Found(article) if article.draft));
    }

    #[tokio::test]
    async fn an_article_not_told_in_the_reader_s_language_says_where_to_read_it() {
        let handler = BlogQueryHandler::new(blog().await);

        let lookup = handler
            .handle(get(Actor::Visitor, Language::English, "les-couches"))
            .await
            .expect("read");

        assert_eq!(
            lookup,
            ArticleLookup::Elsewhere {
                language: Language::French,
                slug: slug("les-couches"),
                title: "Les couches".to_owned(),
            }
        );
    }

    #[tokio::test]
    async fn a_french_address_in_english_leads_to_the_english_version() {
        let handler = BlogQueryHandler::new(blog().await);

        let lookup = handler
            .handle(get(Actor::Visitor, Language::English, "le-cache"))
            .await
            .expect("read");

        assert_eq!(
            lookup,
            ArticleLookup::Elsewhere {
                language: Language::English,
                slug: slug("caching"),
                title: "Caching".to_owned(),
            }
        );
    }

    #[tokio::test]
    async fn a_section_kept_from_the_reader_is_not_in_the_article() {
        let heading = |text: &str, visibility| Block::Heading {
            level: 2,
            text: text.to_owned(),
            visibility,
        };
        let body = Document::new(vec![
            heading("Context", Visibility::Public),
            heading("Figures", Visibility::Restricted),
            heading("Notes", Visibility::Private),
        ])
        .expect("a document");
        let text = Draft::new("Kept", "In short.", body).expect("a draft");
        let written = Utc::now();
        let publication = Publication::restore(text.clone(), written, written);
        let version = Version::restore(
            Language::English,
            slug("kept"),
            text,
            Some(publication),
            written,
        );
        let article = Article::restore(Uuid::new_v4(), vec![], false, vec![version], written)
            .expect("an article");
        let blog = blog().await;
        blog.save(&article).await.expect("saved");
        let handler = BlogQueryHandler::new(blog);
        let recruiter = Actor::Account {
            id: Uuid::nil(),
            grants: vec![Grant::Recruiter],
        };

        for (actor, sections) in [(Actor::Visitor, 1), (recruiter, 2), (owner(), 3)] {
            let ArticleLookup::Found(article) = handler
                .handle(get(actor, Language::English, "kept"))
                .await
                .expect("read")
            else {
                panic!("the article is published");
            };

            assert_eq!(article.body.blocks().len(), sections);
        }
    }
}
