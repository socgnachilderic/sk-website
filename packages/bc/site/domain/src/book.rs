use std::collections::BTreeMap;

use sk_kernel::{Language, Slug};

use crate::QuoteSlug;
use crate::error::{ValidationError, every_language, non_empty, optional};

/// A book of the reading notebook, in one language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookText {
    title: String,
    author: String,
    note: Option<String>,
}

impl BookText {
    /// # Errors
    ///
    /// [`ValidationError::Empty`] when the title or the author is blank.
    pub fn new(title: &str, author: &str, note: Option<&str>) -> Result<Self, ValidationError> {
        Ok(Self {
            title: non_empty("title", title)?,
            author: non_empty("author", author)?,
            note: optional(note),
        })
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn author(&self) -> &str {
        &self.author
    }

    /// What the owner took from it, in a sentence or two.
    pub fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
}

/// A book the owner read, and the passage they kept from it: a quote of the
/// library, which the footer of every page may show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Book {
    slug: Slug,
    passage: QuoteSlug,
    finished: Option<u16>,
    texts: BTreeMap<Language, BookText>,
}

impl Book {
    /// # Errors
    ///
    /// [`ValidationError::InvalidYear`] when `finished` is not a four-digit
    /// year, [`ValidationError::MissingText`] when a language has no text.
    pub fn new(
        slug: Slug,
        passage: QuoteSlug,
        finished: Option<u16>,
        texts: BTreeMap<Language, BookText>,
    ) -> Result<Self, ValidationError> {
        if let Some(year) = finished
            && !(1000..=9999).contains(&year)
        {
            return Err(ValidationError::InvalidYear {
                value: year.to_string(),
            });
        }

        every_language(&format!("the book {slug}"), &texts)?;
        Ok(Self {
            slug,
            passage,
            finished,
            texts,
        })
    }

    pub fn slug(&self) -> &Slug {
        &self.slug
    }

    /// The quote kept from the book.
    pub fn passage(&self) -> &QuoteSlug {
        &self.passage
    }

    /// The year the owner finished it, when they remember.
    pub fn finished(&self) -> Option<u16> {
        self.finished
    }

    /// # Panics
    ///
    /// Never: the constructor checked that every language has a text.
    pub fn text(&self, language: Language) -> &BookText {
        self.texts
            .get(&language)
            .expect("a book has a text in every language")
    }

    pub fn texts(&self) -> &BTreeMap<Language, BookText> {
        &self.texts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(languages: &[Language]) -> BTreeMap<Language, BookText> {
        languages
            .iter()
            .map(|language| {
                let text =
                    BookText::new("Terre des hommes", "Saint-Exupéry", None).expect("a text");
                (*language, text)
            })
            .collect()
    }

    fn book(finished: Option<u16>, languages: &[Language]) -> Result<Book, ValidationError> {
        Book::new(
            "terre-des-hommes".parse().expect("a slug"),
            "saint-exupery-perfection".parse().expect("a slug"),
            finished,
            texts(languages),
        )
    }

    #[test]
    fn a_book_reads_in_every_language() {
        assert!(book(Some(2019), &Language::ALL).is_ok());
        assert!(matches!(
            book(None, &[Language::French]),
            Err(ValidationError::MissingText {
                language: Language::English,
                ..
            })
        ));
    }

    #[test]
    fn a_year_has_four_digits() {
        assert!(matches!(
            book(Some(19), &Language::ALL),
            Err(ValidationError::InvalidYear { .. })
        ));
    }

    #[test]
    fn a_blank_note_is_no_note() {
        let text = BookText::new("Title", "Author", Some("  ")).expect("a text");
        assert_eq!(text.note(), None);
    }
}
