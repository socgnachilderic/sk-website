//! Reading articles. A visitor or a recruiter gets what is published; the
//! owner gets the drafts too, marked as such, to review them on the page
//! readers will see.

mod editing;
mod featured_articles;
mod get_article;
mod list_articles;
mod name_writing;

use std::sync::Arc;

use blog_domain::{Article, ArticleRepository, Draft, Language, Topic, TopicRepository, Version};
use chrono::{DateTime, Utc};
use sk_kernel::{Actor, Grant};

pub use editing::{EditArticle, OwnerArticles, OwnerTopics};
pub use featured_articles::FeaturedArticles;
pub use get_article::GetArticle;
pub use list_articles::ListArticles;
pub use name_writing::{NameWriting, WritingName};

use crate::{ArticleCard, BlogError, TopicDto};

#[derive(Debug)]
pub struct BlogQueryHandler<R> {
    blog: Arc<R>,
}

impl<R> BlogQueryHandler<R> {
    pub fn new(blog: Arc<R>) -> Self {
        Self { blog }
    }
}

impl<R: ArticleRepository + TopicRepository> BlogQueryHandler<R> {
    /// The articles `actor` may read, with every topic.
    async fn readable(&self, actor: &Actor) -> Result<(Vec<Article>, Vec<Topic>), BlogError> {
        let articles = self
            .blog
            .all()
            .await?
            .into_iter()
            .filter(|article| {
                article.is_on_site()
                    && article
                        .versions()
                        .iter()
                        .any(|version| Shown::of(version, actor).is_some())
            })
            .collect();
        Ok((articles, self.blog.topics().await?))
    }
}

/// The text of a version a reader gets: what is published, or the draft for
/// the owner.
pub(crate) struct Shown<'a> {
    pub(crate) version: &'a Version,
    pub(crate) text: &'a Draft,
    pub(crate) published: Option<DateTime<Utc>>,
    pub(crate) revised: Option<DateTime<Utc>>,
    pub(crate) draft: bool,
}

impl<'a> Shown<'a> {
    pub(crate) fn of(version: &'a Version, actor: &Actor) -> Option<Self> {
        let publication = version.publication();
        let published = publication.map(blog_domain::Publication::first);
        let revised = publication
            .filter(|publication| publication.last() > publication.first())
            .map(blog_domain::Publication::last);

        if actor.holds(Grant::Owner) {
            return Some(Self {
                version,
                text: version.draft(),
                published,
                revised,
                draft: version.has_unpublished_changes(),
            });
        }

        publication.map(|publication| Self {
            version,
            text: publication.text(),
            published,
            revised,
            draft: false,
        })
    }

    /// The version of `article` shown to a reader of `language`: theirs when
    /// they may read it, the other one otherwise.
    pub(crate) fn in_language(
        article: &'a Article,
        language: Language,
        actor: &Actor,
    ) -> Option<Self> {
        article
            .version(language)
            .and_then(|version| Self::of(version, actor))
            .or_else(|| {
                article
                    .versions()
                    .iter()
                    .filter(|version| version.language() != language)
                    .find_map(|version| Self::of(version, actor))
            })
    }
}

/// The topics of `article`, named in `language`, in the article's order.
pub(crate) fn topics_of(article: &Article, topics: &[Topic], language: Language) -> Vec<TopicDto> {
    article
        .topics()
        .iter()
        .filter_map(|slug| topics.iter().find(|topic| topic.slug() == slug))
        .map(|topic| TopicDto::of(topic, language))
        .collect()
}

/// `article` as a card for a reader of `language`.
pub(crate) fn card(
    article: &Article,
    topics: &[Topic],
    language: Language,
    actor: &Actor,
) -> Option<ArticleCard> {
    let shown = Shown::in_language(article, language, actor)?;
    Some(ArticleCard {
        id: article.id(),
        form: article.form(),
        language: shown.version.language(),
        slug: shown.version.slug().clone(),
        title: shown.text.title().to_owned(),
        summary: shown.text.summary().to_owned(),
        published: shown.published,
        topics: topics_of(article, topics, language),
        featured: article.is_featured(),
        addresses: article
            .versions()
            .iter()
            .filter(|version| Shown::of(version, actor).is_some())
            .map(|version| (version.language(), version.slug().clone()))
            .collect(),
    })
}

/// The latest published first; drafts, which only the owner sees, on top.
pub(crate) fn newest_first(cards: &mut [ArticleCard]) {
    cards.sort_by_key(|card| std::cmp::Reverse(card.published.unwrap_or(DateTime::<Utc>::MAX_UTC)));
}
