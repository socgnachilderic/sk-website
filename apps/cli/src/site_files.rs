//! The YAML files of the reading notebook and of the publications put
//! forward on the home page (see `content-example/reading.yaml` and
//! `content-example/posts.yaml`).

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::Context;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use site_application::commands::{ImportPosts, ImportReading};
use site_domain::{Book, BookText, NotablePost, PostText};
use sk_kernel::Language;

fn read<T: DeserializeOwned>(path: &Path, what: &str) -> anyhow::Result<T> {
    let content =
        std::fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))?;
    serde_norway::from_str(&content)
        .with_context(|| format!("{} is not a valid {what} file", path.display()))
}

fn by_language<T, U>(
    entries: BTreeMap<String, T>,
    build: impl Fn(T) -> anyhow::Result<U>,
) -> anyhow::Result<BTreeMap<Language, U>> {
    entries
        .into_iter()
        .map(|(code, entry)| Ok((code.parse::<Language>()?, build(entry)?)))
        .collect()
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReadingFile {
    books: Vec<BookEntry>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct BookEntry {
    slug: String,
    /// The slug of the quote kept from the book.
    passage: String,
    finished: Option<u16>,
    /// Language code → text.
    texts: BTreeMap<String, BookTextEntry>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct BookTextEntry {
    title: String,
    author: String,
    note: Option<String>,
}

impl ReadingFile {
    pub(crate) fn read(path: &Path) -> anyhow::Result<Self> {
        read(path, "reading notebook")
    }

    pub(crate) fn into_command(self) -> anyhow::Result<ImportReading> {
        let books = self
            .books
            .into_iter()
            .map(|entry| {
                let name = entry.slug.clone();
                let texts = by_language(entry.texts, |text| {
                    Ok(BookText::new(
                        &text.title,
                        &text.author,
                        text.note.as_deref(),
                    )?)
                })?;
                Book::new(
                    entry.slug.parse()?,
                    entry.passage.parse()?,
                    entry.finished,
                    texts,
                )
                .with_context(|| format!("in `{name}`"))
            })
            .collect::<anyhow::Result<_>>()?;
        Ok(ImportReading { books })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PostsFile {
    posts: Vec<PostEntry>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PostEntry {
    slug: String,
    network: String,
    url: String,
    /// `YYYY-MM`.
    published: String,
    /// Language code → text.
    texts: BTreeMap<String, PostTextEntry>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PostTextEntry {
    title: String,
    excerpt: String,
}

impl PostsFile {
    pub(crate) fn read(path: &Path) -> anyhow::Result<Self> {
        read(path, "posts")
    }

    pub(crate) fn into_command(self) -> anyhow::Result<ImportPosts> {
        let posts = self
            .posts
            .into_iter()
            .map(|entry| {
                let name = entry.slug.clone();
                let texts = by_language(entry.texts, |text| {
                    Ok(PostText::new(&text.title, &text.excerpt)?)
                })?;
                NotablePost::new(
                    entry.slug.parse()?,
                    entry.network.parse()?,
                    &entry.url,
                    entry.published.parse()?,
                    texts,
                )
                .with_context(|| format!("in `{name}`"))
            })
            .collect::<anyhow::Result<_>>()?;
        Ok(ImportPosts { posts })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example(name: &str) -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../content-example")
            .join(name)
    }

    #[test]
    fn the_example_notebook_is_valid() {
        let command = ReadingFile::read(&example("reading.yaml"))
            .expect("readable")
            .into_command()
            .expect("valid");

        assert_eq!(command.books.len(), 3);
    }

    #[test]
    fn the_example_posts_are_valid() {
        let command = PostsFile::read(&example("posts.yaml"))
            .expect("readable")
            .into_command()
            .expect("valid");

        assert_eq!(command.posts.len(), 2);
    }
}
