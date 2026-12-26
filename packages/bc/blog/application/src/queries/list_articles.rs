use blog_domain::{ArticleRepository, Form, Language, Slug, TopicRepository};
use sk_kernel::{Actor, QueryHandler};

use super::{BlogQueryHandler, card, newest_first};
use crate::{ArticleList, BlogError, TopicDto, TopicFacet};

/// The writings of a `form` a reader may see, for a reader of `language`,
/// filed under `topic` when one is given.
#[derive(Debug, Clone)]
pub struct ListArticles {
    pub actor: Actor,
    pub language: Language,
    pub form: Form,
    pub topic: Option<Slug>,
}

impl<R: ArticleRepository + TopicRepository> QueryHandler<ListArticles> for BlogQueryHandler<R> {
    type Output = ArticleList;
    type Error = BlogError;

    async fn handle(&self, query: ListArticles) -> Result<ArticleList, BlogError> {
        let (mut articles, topics) = self.readable(&query.actor).await?;
        articles.retain(|article| article.form() == query.form);
        let facets = topics
            .iter()
            .map(|topic| TopicFacet {
                topic: TopicDto::of(topic, query.language),
                count: articles
                    .iter()
                    .filter(|article| article.topics().contains(topic.slug()))
                    .count(),
            })
            .filter(|facet| facet.count > 0)
            .collect();
        let mut cards: Vec<_> = articles
            .iter()
            .filter(|article| {
                query
                    .topic
                    .as_ref()
                    .is_none_or(|topic| article.topics().contains(topic))
            })
            .filter_map(|article| card(article, &topics, query.language, &query.actor))
            .collect();
        newest_first(&mut cards);
        Ok(ArticleList {
            articles: cards,
            topics: facets,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ArticleLookup;
    use crate::queries::GetArticle;
    use crate::testing::{blog, owner, slug, version};

    fn list(actor: Actor, language: Language, topic: Option<&str>) -> ListArticles {
        ListArticles {
            actor,
            language,
            form: Form::Article,
            topic: topic.map(slug),
        }
    }

    #[tokio::test]
    async fn a_draft_is_the_owner_s_only() {
        let handler = BlogQueryHandler::new(blog().await);

        let visitor = handler
            .handle(list(Actor::Visitor, Language::French, None))
            .await
            .expect("listed");
        let owner = handler
            .handle(list(owner(), Language::French, None))
            .await
            .expect("listed");

        let titles = |list: &ArticleList| {
            list.articles
                .iter()
                .map(|a| a.title.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(titles(&visitor), ["Le cache", "Les couches"]);
        assert_eq!(titles(&owner), ["Brouillon", "Le cache", "Les couches"]);
        assert!(owner.articles[0].published.is_none());
    }

    #[tokio::test]
    async fn an_untranslated_article_shows_in_its_own_language() {
        let handler = BlogQueryHandler::new(blog().await);

        let english = handler
            .handle(list(Actor::Visitor, Language::English, None))
            .await
            .expect("listed");

        let shown: Vec<_> = english
            .articles
            .iter()
            .map(|card| (card.title.as_str(), card.language))
            .collect();
        assert_eq!(
            shown,
            [
                ("Caching", Language::English),
                ("Les couches", Language::French)
            ]
        );
    }

    #[tokio::test]
    async fn articles_are_browsed_by_topic() {
        let handler = BlogQueryHandler::new(blog().await);

        let rust = handler
            .handle(list(Actor::Visitor, Language::English, Some("rust")))
            .await
            .expect("listed");

        assert_eq!(rust.articles.len(), 1);
        assert_eq!(rust.articles[0].topics[1].name, "Rust");
        let facets: Vec<_> = rust
            .topics
            .iter()
            .map(|facet| (facet.topic.name.as_str(), facet.count))
            .collect();
        assert_eq!(facets, [("Architecture", 2), ("Rust", 1)]);
    }

    #[tokio::test]
    async fn workshops_are_listed_apart_and_found_at_their_own_address() {
        let blog = blog().await;
        let mut workshop = blog_domain::Article::new(
            uuid::Uuid::new_v4(),
            version(Language::French, "un-serveur", "Un serveur", true),
        )
        .told_as(Form::Workshop);
        workshop.file_under(vec![slug("rust")]).expect("filed");
        blog.save(&workshop).await.expect("saved");
        let handler = BlogQueryHandler::new(blog);

        let rust = |form| ListArticles {
            form,
            ..list(Actor::Visitor, Language::French, Some("rust"))
        };
        let titles = |list: ArticleList| -> Vec<String> {
            list.articles.into_iter().map(|card| card.title).collect()
        };
        let articles = handler.handle(rust(Form::Article)).await.expect("listed");
        assert_eq!(titles(articles), ["Le cache"]);
        let workshops = handler.handle(rust(Form::Workshop)).await.expect("listed");
        assert_eq!(workshops.topics.len(), 1);
        assert_eq!(titles(workshops), ["Un serveur"]);

        let read = |form, language| GetArticle {
            actor: Actor::Visitor,
            language,
            form,
            slug: slug("un-serveur"),
        };

        for language in Language::ALL {
            assert_eq!(
                handler
                    .handle(read(Form::Article, language))
                    .await
                    .expect("read"),
                ArticleLookup::Missing
            );
        }

        assert!(matches!(
            handler
                .handle(read(Form::Workshop, Language::French))
                .await
                .expect("read"),
            ArticleLookup::Found(_)
        ));
    }
}
