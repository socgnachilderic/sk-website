use serde::{Deserialize, Serialize};

use super::Form;
use crate::features::discussion::DiscussionView;
use crate::features::document::BlockView;
use crate::i18n::Locale;
use crate::shared::i18n::Date;

/// A topic, named in the reader's language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct TopicView {
    pub(crate) slug: String,
    pub(crate) name: String,
}

/// An article as a card of a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ArticleCardView {
    pub(crate) form: Form,
    /// The reader's language, unless the article is not told in it.
    pub(crate) language: Locale,
    pub(crate) slug: String,
    pub(crate) title: String,
    pub(crate) summary: String,
    /// The day it was first published; `None` for a draft, which only the
    /// owner receives.
    pub(crate) published: Option<Date>,
    pub(crate) topics: Vec<TopicView>,
}

/// The articles of a list, and the topics to filter them by.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ArticlesView {
    pub(crate) articles: Vec<ArticleCardView>,
    /// Each topic and how many articles it holds, before the filter.
    pub(crate) topics: Vec<(TopicView, usize)>,
}

/// A whole article in the reader's language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ArticleView {
    pub(crate) form: Form,
    pub(crate) language: Locale,
    pub(crate) slug: String,
    pub(crate) title: String,
    pub(crate) summary: String,
    pub(crate) blocks: Vec<BlockView>,
    pub(crate) published: Option<Date>,
    /// The day it was last published again, when later than the first.
    pub(crate) revised: Option<Date>,
    pub(crate) topics: Vec<TopicView>,
    /// `(language, slug)` of each other language it is told in.
    pub(crate) translations: Vec<(Locale, String)>,
    /// The owner reads the draft: never published, or changed since.
    pub(crate) draft: bool,
    /// What is said about it; `None` until it is published, or when it
    /// could not be read.
    pub(crate) discussion: Option<DiscussionView>,
}

/// What a reader finds at an article's address.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum ArticleAnswer {
    Found(Box<ArticleView>),
    /// Not told in the reader's language at this address: where to read it.
    Elsewhere {
        language: Locale,
        slug: String,
        title: String,
    },
    Missing,
}

#[cfg(feature = "ssr")]
mod from_dto {
    use blog_application::{ArticleCard, ArticleDto, ArticleList, ArticleLookup, TopicDto};

    use super::{ArticleAnswer, ArticleCardView, ArticleView, ArticlesView, Form, TopicView};
    use crate::features::document::shown_blocks;

    impl From<TopicDto> for TopicView {
        fn from(dto: TopicDto) -> Self {
            Self {
                slug: dto.slug.to_string(),
                name: dto.name,
            }
        }
    }

    impl From<ArticleCard> for ArticleCardView {
        fn from(dto: ArticleCard) -> Self {
            Self {
                form: dto.form.into(),
                language: dto.language.into(),
                slug: dto.slug.to_string(),
                title: dto.title,
                summary: dto.summary,
                published: dto.published.map(Into::into),
                topics: dto.topics.into_iter().map(TopicView::from).collect(),
            }
        }
    }

    impl From<ArticleList> for ArticlesView {
        fn from(dto: ArticleList) -> Self {
            Self {
                articles: dto
                    .articles
                    .into_iter()
                    .map(ArticleCardView::from)
                    .collect(),
                topics: dto
                    .topics
                    .into_iter()
                    .map(|facet| (facet.topic.into(), facet.count))
                    .collect(),
            }
        }
    }

    impl From<ArticleDto> for ArticleView {
        fn from(dto: ArticleDto) -> Self {
            let form = Form::from(dto.form);
            Self {
                form,
                language: dto.language.into(),
                slug: dto.slug.to_string(),
                title: dto.title,
                summary: dto.summary,
                // No imported drawings here: figures are blocks.
                blocks: shown_blocks(&dto.body, form.content(), |_| None),
                published: dto.published.map(Into::into),
                revised: dto.revised.map(Into::into),
                topics: dto.topics.into_iter().map(TopicView::from).collect(),
                translations: dto
                    .translations
                    .into_iter()
                    .map(|(language, slug)| (language.into(), slug.to_string()))
                    .collect(),
                draft: dto.draft,
                discussion: None,
            }
        }
    }

    impl From<ArticleLookup> for ArticleAnswer {
        fn from(lookup: ArticleLookup) -> Self {
            match lookup {
                ArticleLookup::Found(article) => Self::Found(Box::new((*article).into())),
                ArticleLookup::Elsewhere {
                    language,
                    slug,
                    title,
                } => Self::Elsewhere {
                    language: language.into(),
                    slug: slug.to_string(),
                    title,
                },
                ArticleLookup::Missing => Self::Missing,
            }
        }
    }
}
