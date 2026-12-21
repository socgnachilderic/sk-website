//! How the owner files articles: under the topics they manage, on the home
//! page, or away for good; and the topics themselves.

#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

/// A topic as the owner manages it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct OwnerTopicView {
    pub(crate) slug: String,
    pub(crate) french: String,
    pub(crate) english: String,
    /// How many articles are filed under it.
    pub(crate) articles: usize,
}

impl OwnerTopicView {
    /// Its name in `language` (`fr` or `en`).
    pub(crate) fn name(&self, language: &str) -> &str {
        if language == "fr" {
            &self.french
        } else {
            &self.english
        }
    }
}

#[cfg(feature = "ssr")]
fn topic_slug(slug: &str) -> Result<sk_kernel::Slug, ServerFnError> {
    slug.parse()
        .map_err(|_| ServerFnError::new("not a topic's slug"))
}

/// Every topic, in the owner's order, with how many articles each holds.
#[server]
pub(crate) async fn list_owner_topics() -> Result<Vec<OwnerTopicView>, ServerFnError> {
    use blog_application::queries::OwnerTopics;
    use sk_kernel::{Language, QueryHandler};

    use super::writing::failure;
    use crate::server::session::{actor, app_state};

    let topics = app_state()?
        .blog_desk
        .handle(OwnerTopics {
            actor: actor().await?,
        })
        .await
        .map_err(|error| failure(error, "list the topics"))?;
    Ok(topics
        .into_iter()
        .map(|topic| OwnerTopicView {
            slug: topic.slug.to_string(),
            french: topic.name(Language::French).to_owned(),
            english: topic.name(Language::English).to_owned(),
            articles: topic.articles,
        })
        .collect())
}

/// Names a topic in both languages: a new one without `slug`, else the
/// one at `slug`. Answers its slug.
#[server]
pub(crate) async fn name_topic(
    slug: Option<String>,
    french: String,
    english: String,
) -> Result<String, ServerFnError> {
    use blog_application::commands::NameTopic;
    use sk_kernel::{CommandHandler, Language};

    use super::writing::{failure, forget};
    use crate::server::session::{actor, app_state};

    let slug = slug.as_deref().map(topic_slug).transpose()?;
    let slug = app_state()?
        .blog_writer
        .handle(NameTopic {
            actor: actor().await?,
            slug,
            names: vec![(Language::French, french), (Language::English, english)],
        })
        .await
        .map_err(|error| failure(error, "name the topic"))?;
    forget()?;
    Ok(slug.to_string())
}

/// Forgets a topic; the articles filed under it keep their others.
#[server]
pub(crate) async fn remove_topic(slug: String) -> Result<(), ServerFnError> {
    use blog_application::commands::RemoveTopic;
    use sk_kernel::CommandHandler;

    use super::writing::{failure, forget};
    use crate::server::session::{actor, app_state};

    app_state()?
        .blog_writer
        .handle(RemoveTopic {
            actor: actor().await?,
            slug: topic_slug(&slug)?,
        })
        .await
        .map_err(|error| failure(error, "remove the topic"))?;
    forget()
}

/// Files the article under `topics`, in that order.
// JSON keeps an empty list of topics, which a form body drops.
#[server(input = leptos::server_fn::codec::Json)]
pub(crate) async fn file_article(id: String, topics: Vec<String>) -> Result<(), ServerFnError> {
    use blog_application::commands::FileArticle;
    use sk_kernel::CommandHandler;

    use super::writing::{article_id, failure, forget};
    use crate::server::session::{actor, app_state};

    let topics = topics
        .iter()
        .map(|slug| topic_slug(slug))
        .collect::<Result<Vec<_>, _>>()?;
    app_state()?
        .blog_writer
        .handle(FileArticle {
            actor: actor().await?,
            id: article_id(&id)?,
            topics,
        })
        .await
        .map_err(|error| failure(error, "file the article"))?;
    forget()
}

/// Puts the article forward on the home page, or stops doing so.
#[server]
pub(crate) async fn feature_article(id: String, featured: bool) -> Result<(), ServerFnError> {
    use blog_application::commands::FeatureArticle;
    use sk_kernel::CommandHandler;

    use super::writing::{article_id, failure, forget};
    use crate::server::session::{actor, app_state};

    app_state()?
        .blog_writer
        .handle(FeatureArticle {
            actor: actor().await?,
            id: article_id(&id)?,
            featured,
        })
        .await
        .map_err(|error| failure(error, "feature the article"))?;
    forget()
}

/// Forgets the article, every language of it.
#[server]
pub(crate) async fn delete_article(id: String) -> Result<(), ServerFnError> {
    use blog_application::commands::DeleteArticle;
    use sk_kernel::CommandHandler;

    use super::writing::{article_id, failure, forget};
    use crate::server::session::{actor, app_state};

    app_state()?
        .blog_writer
        .handle(DeleteArticle {
            actor: actor().await?,
            id: article_id(&id)?,
        })
        .await
        .map_err(|error| failure(error, "delete the article"))?;
    forget()
}
