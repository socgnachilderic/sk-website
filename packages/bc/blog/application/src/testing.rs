//! Test doubles shared by the use case tests.

#![allow(
    clippy::unused_async_trait_impl,
    reason = "the repository ports are asynchronous; the in-memory double has nothing to await"
)]

use std::sync::{Arc, Mutex, MutexGuard};

use blog_domain::{
    Article, ArticleRepository, Block, Document, Draft, Inline, Language, Publication, Slug, Topic,
    TopicRepository, Version,
};
use chrono::{DateTime, TimeZone, Utc};
use sk_kernel::{Actor, Grant, RepositoryError};
use uuid::Uuid;

/// A poisoned lock only means another test thread panicked.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[derive(Debug, Default)]
pub(crate) struct InMemoryBlog {
    articles: Mutex<Vec<Article>>,
    topics: Mutex<Vec<Topic>>,
}

impl ArticleRepository for InMemoryBlog {
    async fn save(&self, article: &Article) -> Result<(), RepositoryError> {
        let mut all = lock(&self.articles);
        all.retain(|known| known.id() != article.id());
        all.push(article.clone());
        Ok(())
    }

    async fn find(&self, id: Uuid) -> Result<Option<Article>, RepositoryError> {
        Ok(lock(&self.articles).iter().find(|a| a.id() == id).cloned())
    }

    async fn find_by_slug(
        &self,
        language: Language,
        slug: &Slug,
    ) -> Result<Option<Article>, RepositoryError> {
        Ok(lock(&self.articles)
            .iter()
            .find(|article| article.version(language).is_some_and(|v| v.slug() == slug))
            .cloned())
    }

    async fn all(&self) -> Result<Vec<Article>, RepositoryError> {
        Ok(lock(&self.articles).clone())
    }

    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError> {
        lock(&self.articles).retain(|article| article.id() != id);
        Ok(())
    }
}

impl TopicRepository for InMemoryBlog {
    async fn save_topic(&self, topic: &Topic) -> Result<(), RepositoryError> {
        let mut all = lock(&self.topics);

        match all.iter_mut().find(|known| known.slug() == topic.slug()) {
            Some(known) => *known = topic.clone(),
            None => all.push(topic.clone()),
        }

        Ok(())
    }

    async fn topics(&self) -> Result<Vec<Topic>, RepositoryError> {
        Ok(lock(&self.topics).clone())
    }

    async fn delete_topic(&self, slug: &Slug) -> Result<(), RepositoryError> {
        lock(&self.topics).retain(|topic| topic.slug() != slug);

        for article in lock(&self.articles).iter_mut() {
            let kept = article
                .topics()
                .iter()
                .filter(|topic| *topic != slug)
                .cloned()
                .collect();
            article
                .file_under(kept)
                .expect("fewer topics stay distinct");
        }

        Ok(())
    }
}

pub(crate) fn slug(value: &str) -> Slug {
    value.parse().expect("a slug")
}

pub(crate) fn owner() -> Actor {
    Actor::Account {
        id: Uuid::nil(),
        grants: vec![Grant::Owner],
    }
}

pub(crate) fn topic(at: &str, french: &str, english: &str) -> Topic {
    Topic::new(
        slug(at),
        [
            (Language::French, french.to_owned()),
            (Language::English, english.to_owned()),
        ],
    )
    .expect("a topic")
}

fn day(day: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 11, day, 9, 0, 0)
        .single()
        .expect("a date")
}

fn draft(title: &str) -> Draft {
    let body = Document::new(vec![Block::Paragraph {
        children: vec![Inline::Text {
            text: format!("{title}, the body."),
        }],
    }])
    .expect("a document");
    Draft::new(title, "In short.", body).expect("a draft")
}

/// A version written on the first, and published on `published_on` when it
/// is given.
fn dated(language: Language, at: &str, title: &str, published_on: Option<u32>) -> Version {
    let text = draft(title);
    let publication = published_on.map(|on| Publication::restore(text.clone(), day(on), day(on)));
    Version::restore(language, slug(at), text, publication, day(1))
}

pub(crate) fn version(language: Language, at: &str, title: &str, published: bool) -> Version {
    dated(language, at, title, published.then_some(2))
}

/// Three articles: « Les couches » (French only, published on the 2nd,
/// architecture), « Le cache » / « Caching » (both published on the 5th,
/// featured, architecture and rust) and « Brouillon » (a French draft,
/// featured).
pub(crate) async fn blog() -> Arc<InMemoryBlog> {
    let blog = Arc::new(InMemoryBlog::default());

    for topic in [
        topic("architecture", "Architecture", "Architecture"),
        topic("rust", "Rust", "Rust"),
    ] {
        blog.save_topic(&topic).await.expect("saved");
    }

    let article = |versions, topics: &[&str], featured| {
        Article::restore(
            Uuid::new_v4(),
            topics.iter().map(|value| slug(value)).collect(),
            featured,
            versions,
            day(1),
        )
        .expect("an article")
    };

    for article in [
        article(
            vec![dated(
                Language::French,
                "les-couches",
                "Les couches",
                Some(2),
            )],
            &["architecture"],
            false,
        ),
        article(
            vec![
                dated(Language::French, "le-cache", "Le cache", Some(5)),
                dated(Language::English, "caching", "Caching", Some(5)),
            ],
            &["architecture", "rust"],
            true,
        ),
        article(
            vec![dated(Language::French, "brouillon", "Brouillon", None)],
            &[],
            true,
        ),
    ] {
        blog.save(&article).await.expect("saved");
    }

    blog
}
