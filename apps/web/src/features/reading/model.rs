use serde::{Deserialize, Serialize};

/// A book of the notebook and its passage, in the page's language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct BookView {
    pub(crate) slug: String,
    pub(crate) title: String,
    pub(crate) author: String,
    pub(crate) finished: Option<u16>,
    /// What the owner took from it.
    pub(crate) note: Option<String>,
    pub(crate) passage: String,
    /// Where the passage stands in the work: a year, a chapter.
    pub(crate) passage_date: Option<String>,
    /// Who translated the passage, or from which language.
    pub(crate) translation_note: Option<String>,
}

impl BookView {
    /// The anchor of the book in the notebook.
    pub(crate) fn anchor(&self) -> String {
        format!("book-{}", self.slug)
    }
}

#[cfg(feature = "ssr")]
impl From<site_application::BookDto> for BookView {
    fn from(book: site_application::BookDto) -> Self {
        Self {
            slug: book.slug,
            title: book.title,
            author: book.author,
            finished: book.finished,
            note: book.note,
            passage: book.passage.text,
            passage_date: book.passage.date,
            translation_note: book.passage.translation_note,
        }
    }
}
