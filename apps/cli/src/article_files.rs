//! The folder of the articles (see `content-example/articles/`):
//!
//! ```text
//! topics.yaml            every topic: slug and its name in each language
//! <folder>/
//!     article.yaml       topics, featured, and each language's address,
//!                        title, summary and publication date
//!     fr.md, en.md       the text in each language it is told in
//! ```
//!
//! A version without a publication date stays a draft.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, bail};
use blog_application::commands::{ImportArticles, ImportedArticle};
use blog_domain::{Draft, Language, Publication, Slug, Topic, Version};
use chrono::{NaiveDate, Utc};
use serde::Deserialize;
use sk_document::markdown::to_document;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TopicsFile {
    topics: Vec<TopicEntry>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TopicEntry {
    slug: String,
    /// Language code → name.
    names: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ArticleFile {
    #[serde(default)]
    topics: Vec<String>,
    #[serde(default)]
    featured: bool,
    /// Language code → its version.
    versions: BTreeMap<String, VersionEntry>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct VersionEntry {
    slug: String,
    title: String,
    #[serde(default)]
    summary: String,
    /// `YYYY-MM-DD`; absent for a draft.
    published: Option<String>,
}

fn read(path: &Path) -> anyhow::Result<String> {
    std::fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))
}

fn slug(value: &str) -> anyhow::Result<Slug> {
    Ok(value.parse()?)
}

/// Reads the whole folder into the import command, checking every file.
pub(crate) fn read_articles(folder: &Path) -> anyhow::Result<ImportArticles> {
    let topics_path = folder.join("topics.yaml");
    let topics: TopicsFile = serde_norway::from_str(&read(&topics_path)?)
        .with_context(|| format!("{} is not a valid topics file", topics_path.display()))?;
    let topics = topics
        .topics
        .into_iter()
        .map(|entry| {
            let names = entry
                .names
                .into_iter()
                .map(|(code, name)| Ok((code.parse::<Language>()?, name)))
                .collect::<anyhow::Result<Vec<_>>>()?;
            Ok(Topic::new(slug(&entry.slug)?, names)?)
        })
        .collect::<anyhow::Result<Vec<_>>>()?;

    let mut folders: Vec<PathBuf> = std::fs::read_dir(folder)
        .with_context(|| format!("cannot list {}", folder.display()))?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    folders.sort();
    let articles = folders
        .iter()
        .map(|folder| read_article(folder).with_context(|| format!("in {}", folder.display())))
        .collect::<anyhow::Result<Vec<_>>>()?;
    Ok(ImportArticles { topics, articles })
}

fn read_article(folder: &Path) -> anyhow::Result<ImportedArticle> {
    let file: ArticleFile = serde_norway::from_str(&read(&folder.join("article.yaml"))?)
        .context("article.yaml is not valid")?;
    let written = Utc::now();
    let mut versions = Vec::new();

    for (code, entry) in file.versions {
        let language: Language = code.parse()?;
        let body = to_document(&read(&folder.join(format!("{code}.md")))?)
            .with_context(|| format!("{code}.md"))?;

        if body.diagrams().next().is_some() {
            bail!("{code}.md: an article cannot show drawings yet");
        }

        let draft = Draft::new(&entry.title, &entry.summary, body)?;
        let publication = entry
            .published
            .as_deref()
            .map(|day| -> anyhow::Result<Publication> {
                let at = NaiveDate::parse_from_str(day, "%Y-%m-%d")
                    .with_context(|| format!("`{day}` is not a day: YYYY-MM-DD"))?
                    .and_time(chrono::NaiveTime::MIN)
                    .and_utc();
                Ok(Publication::restore(draft.clone(), at, at))
            })
            .transpose()?;
        versions.push(Version::restore(
            language,
            slug(&entry.slug)?,
            draft,
            publication,
            written,
        ));
    }

    Ok(ImportedArticle {
        topics: file
            .topics
            .iter()
            .map(|value| slug(value))
            .collect::<anyhow::Result<_>>()?,
        featured: file.featured,
        versions,
    })
}
