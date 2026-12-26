//! Rows of the blog tables, and the articles and topics rebuilt from them.

use std::collections::HashMap;

use blog_domain::{
    Article, Document, Draft, Language, Publication, Slug, Topic, ValidationError, Version,
};
use chrono::{DateTime, Utc};
use sk_kernel::{RepositoryError, Shelf};
use sqlx::types::Json;
use uuid::Uuid;

#[derive(Debug, sqlx::FromRow)]
pub(super) struct TopicNameRow {
    pub(super) topic_slug: String,
    pub(super) language: String,
    pub(super) name: String,
}

#[derive(Debug, sqlx::FromRow)]
pub(super) struct ArticleRow {
    pub(super) article_id: Uuid,
    pub(super) form: String,
    pub(super) featured: bool,
    pub(super) created_at: DateTime<Utc>,
    pub(super) archived_at: Option<DateTime<Utc>>,
    pub(super) trashed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, sqlx::FromRow)]
pub(super) struct ArticleTopicRow {
    pub(super) article_id: Uuid,
    pub(super) topic_slug: String,
}

#[derive(Debug, sqlx::FromRow)]
pub(super) struct VersionRow {
    pub(super) article_id: Uuid,
    pub(super) language: String,
    pub(super) slug: String,
    pub(super) title: String,
    pub(super) summary: String,
    pub(super) body: Json<Document>,
    pub(super) written_at: DateTime<Utc>,
    pub(super) published_title: Option<String>,
    pub(super) published_summary: Option<String>,
    pub(super) published_body: Option<Json<Document>>,
    pub(super) first_published_at: Option<DateTime<Utc>>,
    pub(super) last_published_at: Option<DateTime<Utc>>,
}

fn corrupted(what: impl std::fmt::Display) -> impl Fn(String) -> RepositoryError {
    move |reason| RepositoryError::CorruptedRecord(format!("{what}: {reason}"))
}

fn language(code: &str) -> Result<Language, String> {
    code.parse()
        .map_err(|error: sk_kernel::UnknownLanguage| error.to_string())
}

fn slug(value: &str) -> Result<Slug, String> {
    value
        .parse()
        .map_err(|error: sk_kernel::InvalidValue| error.to_string())
}

fn draft(title: &str, summary: &str, body: Document) -> Result<Draft, String> {
    let body = body.checked().map_err(|error| error.to_string())?;
    Draft::new(title, summary, body).map_err(|error: ValidationError| error.to_string())
}

impl TryFrom<VersionRow> for Version {
    type Error = RepositoryError;

    fn try_from(row: VersionRow) -> Result<Self, Self::Error> {
        let corrupted = corrupted(format!("article {} ({})", row.article_id, row.language));
        let text = draft(&row.title, &row.summary, row.body.0).map_err(&corrupted)?;

        let publication = match (
            row.published_title,
            row.published_summary,
            row.published_body,
            row.first_published_at,
            row.last_published_at,
        ) {
            (Some(title), Some(summary), Some(body), Some(first), Some(last)) => {
                Some(Publication::restore(
                    draft(&title, &summary, body.0).map_err(&corrupted)?,
                    first,
                    last,
                ))
            }
            _ => None,
        };

        Ok(Version::restore(
            language(&row.language).map_err(&corrupted)?,
            slug(&row.slug).map_err(&corrupted)?,
            text,
            publication,
            row.written_at,
        ))
    }
}

/// Topics rebuilt from their names, in the order of the rows' slugs.
pub(super) fn topics(
    slugs: Vec<String>,
    names: Vec<TopicNameRow>,
) -> Result<Vec<Topic>, RepositoryError> {
    let mut by_slug: HashMap<String, Vec<(Language, String)>> = HashMap::new();

    for row in names {
        let corrupted = corrupted(format!("topic {}", row.topic_slug));
        by_slug
            .entry(row.topic_slug)
            .or_default()
            .push((language(&row.language).map_err(corrupted)?, row.name));
    }

    slugs
        .into_iter()
        .map(|value| {
            let corrupted = corrupted(format!("topic {value}"));
            Topic::new(
                slug(&value).map_err(&corrupted)?,
                by_slug.remove(&value).unwrap_or_default(),
            )
            .map_err(|error| corrupted(error.to_string()))
        })
        .collect()
}

/// Articles rebuilt from their rows, in the order of `articles`.
pub(super) fn articles(
    articles: Vec<ArticleRow>,
    topics: Vec<ArticleTopicRow>,
    versions: Vec<VersionRow>,
) -> Result<Vec<Article>, RepositoryError> {
    let mut topics_of: HashMap<Uuid, Vec<Slug>> = HashMap::new();

    for row in topics {
        let topic =
            slug(&row.topic_slug).map_err(corrupted(format!("article {}", row.article_id)))?;
        topics_of.entry(row.article_id).or_default().push(topic);
    }

    let mut versions_of: HashMap<Uuid, Vec<Version>> = HashMap::new();

    for row in versions {
        versions_of
            .entry(row.article_id)
            .or_default()
            .push(Version::try_from(row)?);
    }

    articles
        .into_iter()
        .map(|row| {
            Article::restore(
                row.article_id,
                topics_of.remove(&row.article_id).unwrap_or_default(),
                row.featured,
                versions_of.remove(&row.article_id).unwrap_or_default(),
                row.created_at,
            )
            .and_then(|article| {
                Ok(article
                    .told_as(row.form.parse()?)
                    .shelved(Shelf::restore(row.archived_at, row.trashed_at)))
            })
            .map_err(|error| corrupted(format!("article {}", row.article_id))(error.to_string()))
        })
        .collect()
}
