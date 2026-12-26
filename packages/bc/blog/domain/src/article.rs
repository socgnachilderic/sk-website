use chrono::{DateTime, Utc};
use sk_document::Document;
use sk_kernel::{Language, Shelf, ShelfError, Slug};
use uuid::Uuid;

use crate::error::bounded;
use crate::{Form, ValidationError};

/// The text of a version: its title, the summary shown on cards and in link
/// previews, and its body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draft {
    title: String,
    summary: String,
    body: Document,
}

impl Draft {
    /// The longest title, in characters.
    pub const TITLE_MAX: usize = 120;
    /// The longest summary, in characters: about two lines on a card.
    pub const SUMMARY_MAX: usize = 280;

    /// The summary may stay empty while the article is written.
    ///
    /// # Errors
    ///
    /// [`ValidationError::Empty`] for a blank title, and
    /// [`ValidationError::TooLong`] for a title or summary past its limit.
    pub fn new(title: &str, summary: &str, body: Document) -> Result<Self, ValidationError> {
        let title = bounded("title", title, Self::TITLE_MAX)?;
        let summary = summary.trim().to_owned();

        if summary.chars().count() > Self::SUMMARY_MAX {
            return Err(ValidationError::TooLong {
                field: "summary",
                max: Self::SUMMARY_MAX,
            });
        }

        Ok(Self {
            title,
            summary,
            body,
        })
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn summary(&self) -> &str {
        &self.summary
    }

    pub fn body(&self) -> &Document {
        &self.body
    }
}

/// The text readers get, and when it was first and last published.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Publication {
    text: Draft,
    first: DateTime<Utc>,
    last: DateTime<Utc>,
}

impl Publication {
    /// Rebuilds a publication read back from storage.
    pub fn restore(text: Draft, first: DateTime<Utc>, last: DateTime<Utc>) -> Self {
        Self { text, first, last }
    }

    pub fn text(&self) -> &Draft {
        &self.text
    }

    /// When readers first got it: the article's date.
    pub fn first(&self) -> DateTime<Utc> {
        self.first
    }

    /// When it was last published again, changes included.
    pub fn last(&self) -> DateTime<Utc> {
        self.last
    }
}

/// An article told in one language: the text being written, and the one
/// published, if any. Its slug is its address in that language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    language: Language,
    slug: Slug,
    draft: Draft,
    publication: Option<Publication>,
    written: DateTime<Utc>,
}

impl Version {
    /// A version never published.
    pub fn new(language: Language, slug: Slug, draft: Draft, written: DateTime<Utc>) -> Self {
        Self::restore(language, slug, draft, None, written)
    }

    /// Rebuilds a version read back from storage.
    pub fn restore(
        language: Language,
        slug: Slug,
        draft: Draft,
        publication: Option<Publication>,
        written: DateTime<Utc>,
    ) -> Self {
        Self {
            language,
            slug,
            draft,
            publication,
            written,
        }
    }

    pub fn language(&self) -> Language {
        self.language
    }

    pub fn slug(&self) -> &Slug {
        &self.slug
    }

    pub fn draft(&self) -> &Draft {
        &self.draft
    }

    pub fn publication(&self) -> Option<&Publication> {
        self.publication.as_ref()
    }

    /// When the draft last changed.
    pub fn written(&self) -> DateTime<Utc> {
        self.written
    }

    /// Whether the draft differs from what readers get, or was never
    /// published.
    pub fn has_unpublished_changes(&self) -> bool {
        self.publication
            .as_ref()
            .is_none_or(|publication| publication.text != self.draft)
    }
}

/// A piece of writing, told in one or both languages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Article {
    id: Uuid,
    form: Form,
    topics: Vec<Slug>,
    featured: bool,
    versions: Vec<Version>,
    created: DateTime<Utc>,
    shelf: Shelf,
}

impl Article {
    /// A new article, told in the language of its first version.
    pub fn new(id: Uuid, first: Version) -> Self {
        let created = first.written;
        Self {
            id,
            form: Form::default(),
            topics: Vec::new(),
            featured: false,
            versions: vec![first],
            created,
            shelf: Shelf::default(),
        }
    }

    /// Rebuilds an article read back from storage.
    ///
    /// # Errors
    ///
    /// [`ValidationError::NoVersion`] without versions,
    /// [`ValidationError::DuplicateVersion`] for two versions in one
    /// language and [`ValidationError::DuplicateTopic`] for a topic named
    /// twice.
    pub fn restore(
        id: Uuid,
        topics: Vec<Slug>,
        featured: bool,
        mut versions: Vec<Version>,
        created: DateTime<Utc>,
    ) -> Result<Self, ValidationError> {
        if versions.is_empty() {
            return Err(ValidationError::NoVersion);
        }

        versions.sort_by_key(|version| version.language);

        if let Some(pair) = versions
            .windows(2)
            .find(|pair| pair[0].language == pair[1].language)
        {
            return Err(ValidationError::DuplicateVersion {
                language: pair[0].language,
            });
        }

        let mut article = Self {
            id,
            form: Form::default(),
            topics: Vec::new(),
            featured,
            versions,
            created,
            shelf: Shelf::default(),
        };
        article.file_under(topics)?;
        Ok(article)
    }

    /// The same text, as a piece of `form`: settled when it is started.
    #[must_use]
    pub fn told_as(mut self, form: Form) -> Self {
        self.form = form;
        self
    }

    /// The same article, put where storage says it stands.
    #[must_use]
    pub fn shelved(mut self, standing: Shelf) -> Self {
        self.shelf = standing;
        self
    }

    pub fn id(&self) -> Uuid {
        self.id
    }

    /// Whether it is an article to read or a workshop to do.
    pub fn form(&self) -> Form {
        self.form
    }

    pub fn topics(&self) -> &[Slug] {
        &self.topics
    }

    pub fn is_featured(&self) -> bool {
        self.featured
    }

    pub fn created(&self) -> DateTime<Utc> {
        self.created
    }

    /// Its versions, French first.
    pub fn versions(&self) -> &[Version] {
        &self.versions
    }

    pub fn version(&self, language: Language) -> Option<&Version> {
        self.versions
            .iter()
            .find(|version| version.language == language)
    }

    /// When any of its drafts last changed.
    pub fn written(&self) -> DateTime<Utc> {
        self.versions
            .iter()
            .map(Version::written)
            .max()
            .unwrap_or(self.created)
    }

    /// Whether it is in use, archived or in the trash.
    pub fn shelf(&self) -> Shelf {
        self.shelf
    }

    /// Its title, in French when it is told in French: how the owner names
    /// it in the journal.
    pub fn title(&self) -> &str {
        self.versions
            .first()
            .map_or("", |version| version.draft.title())
    }

    /// Whether readers may get it: neither archived nor in the trash. Each
    /// version still needs to be published.
    pub fn is_on_site(&self) -> bool {
        self.shelf.is_current()
    }

    /// Takes it off the site and out of the way, publications kept.
    ///
    /// # Errors
    ///
    /// [`ValidationError::Shelf`] when it is in the trash.
    pub fn archive(&mut self, at: DateTime<Utc>) -> Result<(), ValidationError> {
        Ok(self.shelf.archive(at)?)
    }

    /// Takes it out of the archive: readers get what was published again.
    ///
    /// # Errors
    ///
    /// [`ValidationError::Shelf`] when it is in the trash.
    pub fn unarchive(&mut self) -> Result<(), ValidationError> {
        Ok(self.shelf.unarchive()?)
    }

    /// Sends it to the trash: off the site, until restored or deleted.
    pub fn trash(&mut self, at: DateTime<Utc>) {
        self.shelf.trash(at);
    }

    /// Takes it out of the trash, back where it was.
    ///
    /// # Errors
    ///
    /// [`ValidationError::Shelf`] when it is not in the trash.
    pub fn take_out_of_trash(&mut self) -> Result<(), ValidationError> {
        Ok(self.shelf.take_out()?)
    }

    /// Whether its text may change: not while it is in the trash.
    ///
    /// # Errors
    ///
    /// [`ValidationError::Shelf`] when it is in the trash.
    pub fn check_editable(&self) -> Result<(), ValidationError> {
        match self.shelf.place() {
            sk_kernel::Place::Trashed => Err(ShelfError::InTrash.into()),
            _ => Ok(()),
        }
    }

    /// Whether readers get it in at least one language.
    pub fn is_published(&self) -> bool {
        self.versions
            .iter()
            .any(|version| version.publication.is_some())
    }

    /// Writes the draft in `language` at `slug`, adding the translation when
    /// the article was not told in it. What readers get does not change.
    pub fn write(&mut self, language: Language, slug: Slug, draft: Draft, at: DateTime<Utc>) {
        if let Some(version) = self
            .versions
            .iter_mut()
            .find(|version| version.language == language)
        {
            version.slug = slug;
            version.draft = draft;
            version.written = at;
        } else {
            self.versions.push(Version::new(language, slug, draft, at));
            self.versions.sort_by_key(|version| version.language);
        }
    }

    /// Hands readers the draft in `language`.
    ///
    /// # Errors
    ///
    /// [`ValidationError::UnknownVersion`] when the article is not told in
    /// `language`.
    pub fn publish(
        &mut self,
        language: Language,
        at: DateTime<Utc>,
    ) -> Result<(), ValidationError> {
        let version = self.version_mut(language)?;
        let first = version
            .publication
            .as_ref()
            .map_or(at, |publication| publication.first);
        version.publication = Some(Publication {
            text: version.draft.clone(),
            first,
            last: at,
        });
        Ok(())
    }

    /// Takes the version in `language` back from readers; its draft stays.
    ///
    /// # Errors
    ///
    /// [`ValidationError::UnknownVersion`] when the article is not told in
    /// `language`.
    pub fn unpublish(&mut self, language: Language) -> Result<(), ValidationError> {
        self.version_mut(language)?.publication = None;
        Ok(())
    }

    /// Files the article under `topics`, in that order.
    ///
    /// # Errors
    ///
    /// [`ValidationError::DuplicateTopic`] for a topic named twice.
    pub fn file_under(&mut self, topics: Vec<Slug>) -> Result<(), ValidationError> {
        for (index, topic) in topics.iter().enumerate() {
            if topics[..index].contains(topic) {
                return Err(ValidationError::DuplicateTopic {
                    slug: topic.to_string(),
                });
            }
        }

        self.topics = topics;
        Ok(())
    }

    /// Puts the article forward on the home page, or stops doing so.
    pub fn feature(&mut self, featured: bool) {
        self.featured = featured;
    }

    fn version_mut(&mut self, language: Language) -> Result<&mut Version, ValidationError> {
        self.versions
            .iter_mut()
            .find(|version| version.language == language)
            .ok_or(ValidationError::UnknownVersion { language })
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;
    use sk_document::{Block, Inline};

    use super::*;

    fn at(day: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, day, 9, 0, 0)
            .single()
            .expect("a date")
    }

    fn slug(value: &str) -> Slug {
        value.parse().expect("a slug")
    }

    fn draft(title: &str) -> Draft {
        let body = Document::new(vec![Block::Paragraph {
            children: vec![Inline::Text {
                text: format!("{title}, the body."),
            }],
        }])
        .expect("a document");
        Draft::new(title, "", body).expect("a draft")
    }

    fn article() -> Article {
        Article::new(
            Uuid::nil(),
            Version::new(Language::French, slug("premier"), draft("Premier"), at(1)),
        )
    }

    #[test]
    fn publishing_hands_readers_the_draft_of_that_moment() {
        let mut article = article();
        assert!(!article.is_published());

        article.publish(Language::French, at(2)).expect("published");
        article.write(Language::French, slug("premier"), draft("Revu"), at(3));
        let version = article.version(Language::French).expect("french");

        let publication = version.publication().expect("published");
        assert_eq!(publication.text().title(), "Premier");
        assert!(version.has_unpublished_changes());

        article
            .publish(Language::French, at(4))
            .expect("published again");
        let publication = article
            .version(Language::French)
            .and_then(Version::publication)
            .expect("published");
        assert_eq!(publication.text().title(), "Revu");
        assert_eq!((publication.first(), publication.last()), (at(2), at(4)));
    }

    #[test]
    fn a_translation_is_a_version_of_its_own() {
        let mut article = article();
        article.publish(Language::French, at(2)).expect("published");

        article.write(Language::English, slug("first"), draft("First"), at(3));

        let english = article.version(Language::English).expect("english");
        assert!(english.publication().is_none());
        assert_eq!(english.slug().as_str(), "first");
        assert_eq!(
            article
                .versions()
                .iter()
                .map(Version::language)
                .collect::<Vec<_>>(),
            [Language::French, Language::English]
        );
        assert_eq!(article.written(), at(3));
    }

    #[test]
    fn unpublishing_keeps_the_draft() {
        let mut article = article();
        article.publish(Language::French, at(2)).expect("published");

        article.unpublish(Language::French).expect("unpublished");

        assert!(!article.is_published());
        assert_eq!(
            article.version(Language::French).map(|v| v.draft().title()),
            Some("Premier")
        );
        assert_eq!(
            article.publish(Language::English, at(3)),
            Err(ValidationError::UnknownVersion {
                language: Language::English
            })
        );
    }

    #[test]
    fn topics_are_named_once() {
        let mut article = article();

        assert!(
            article
                .file_under(vec![slug("rust"), slug("rust")])
                .is_err()
        );
        article
            .file_under(vec![slug("rust"), slug("architecture")])
            .expect("filed");
        assert_eq!(article.topics().len(), 2);
    }

    #[test]
    fn restoring_refuses_what_could_not_be_written() {
        let version = |language| Version::new(language, slug("x"), draft("X"), at(1));

        assert_eq!(
            Article::restore(Uuid::nil(), vec![], false, vec![], at(1)),
            Err(ValidationError::NoVersion)
        );
        assert_eq!(
            Article::restore(
                Uuid::nil(),
                vec![],
                false,
                vec![version(Language::English), version(Language::English)],
                at(1)
            ),
            Err(ValidationError::DuplicateVersion {
                language: Language::English
            })
        );
    }

    #[test]
    fn an_article_in_the_trash_is_off_the_site_and_left_alone() {
        let mut article = article();
        article.publish(Language::French, at(2)).expect("published");
        article.archive(at(3)).expect("archived");
        assert!(!article.is_on_site());
        assert!(article.check_editable().is_ok());

        article.trash(at(4));

        assert!(article.check_editable().is_err());
        assert!(article.unarchive().is_err());
        article.take_out_of_trash().expect("restored");
        article.unarchive().expect("unarchived");
        assert!(article.is_on_site());
        assert!(article.is_published(), "the publication outlives the trash");
        assert_eq!(article.title(), "Premier");
    }

    #[test]
    fn a_draft_needs_a_title_and_a_short_summary() {
        let body = draft("x").body().clone();

        assert!(Draft::new("  ", "", body.clone()).is_err());
        assert!(Draft::new("Title", &"x".repeat(Draft::SUMMARY_MAX + 1), body).is_err());
    }
}
