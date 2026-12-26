use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use sk_document::Document;
use sk_kernel::Language;

use crate::ValidationError;
use crate::error::{every_language, non_empty, optional};

/// A page of the site told as a document. The code decides which exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PageName {
    About,
    Services,
}

impl PageName {
    pub const ALL: [Self; 2] = [Self::About, Self::Services];

    pub fn code(self) -> &'static str {
        match self {
            Self::About => "about",
            Self::Services => "services",
        }
    }
}

impl FromStr for PageName {
    type Err = ValidationError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|name| name.code() == value)
            .ok_or_else(|| ValidationError::UnknownPage {
                value: value.to_owned(),
            })
    }
}

impl fmt::Display for PageName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// A page in one language.
#[derive(Debug, Clone, PartialEq)]
pub struct PageText {
    title: String,
    lede: Option<String>,
    body: Document,
}

impl PageText {
    /// # Errors
    ///
    /// [`ValidationError::Empty`] when the title is blank,
    /// [`ValidationError::UnknownDrawing`] when the body shows a drawing:
    /// those come with the import of a case study.
    pub fn new(title: &str, lede: Option<&str>, body: Document) -> Result<Self, ValidationError> {
        if let Some(drawing) = body.diagrams().next() {
            return Err(ValidationError::UnknownDrawing {
                name: drawing.to_owned(),
            });
        }

        Ok(Self {
            title: non_empty("title", title)?,
            lede: optional(lede),
            body,
        })
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    /// What the page is about, under its title.
    pub fn lede(&self) -> Option<&str> {
        self.lede.as_deref()
    }

    pub fn body(&self) -> &Document {
        &self.body
    }
}

/// A page the owner writes, published in every language at once: its
/// address and the language menu are the same as any other page's.
#[derive(Debug, Clone, PartialEq)]
pub struct SitePage {
    name: PageName,
    texts: BTreeMap<Language, PageText>,
    published: bool,
}

impl SitePage {
    /// A page nothing is written of yet.
    pub fn blank(name: PageName) -> Self {
        Self {
            name,
            texts: BTreeMap::new(),
            published: false,
        }
    }

    /// A page as stored.
    ///
    /// # Errors
    ///
    /// [`ValidationError::MissingText`] when it is published without a text
    /// in every language.
    pub fn new(
        name: PageName,
        texts: BTreeMap<Language, PageText>,
        published: bool,
    ) -> Result<Self, ValidationError> {
        let mut page = Self {
            name,
            texts,
            published: false,
        };

        if published {
            page.publish()?;
        }

        Ok(page)
    }

    pub fn name(&self) -> PageName {
        self.name
    }

    pub fn is_published(&self) -> bool {
        self.published
    }

    pub fn text(&self, language: Language) -> Option<&PageText> {
        self.texts.get(&language)
    }

    pub fn texts(&self) -> &BTreeMap<Language, PageText> {
        &self.texts
    }

    /// Replaces the text in one language; a published page shows it at once.
    pub fn write(&mut self, language: Language, text: PageText) {
        self.texts.insert(language, text);
    }

    /// Shows the page to everyone.
    ///
    /// # Errors
    ///
    /// [`ValidationError::MissingText`] when a language has no text.
    pub fn publish(&mut self) -> Result<(), ValidationError> {
        every_language(&format!("the page {}", self.name), &self.texts)?;
        self.published = true;
        Ok(())
    }

    /// Takes the page off the site; its texts stay.
    pub fn unpublish(&mut self) {
        self.published = false;
    }
}

#[cfg(test)]
mod tests {
    use sk_document::Block;

    use super::*;

    fn text(title: &str) -> PageText {
        let body = Document::new(vec![Block::Paragraph {
            children: Vec::new(),
        }])
        .expect("a document");
        PageText::new(title, None, body).expect("a text")
    }

    #[test]
    fn a_page_waits_for_every_language_before_it_is_published() {
        let mut page = SitePage::blank(PageName::About);
        page.write(Language::French, text("À propos"));

        assert!(matches!(
            page.publish(),
            Err(ValidationError::MissingText { .. })
        ));
        assert!(!page.is_published());

        page.write(Language::English, text("About"));
        page.publish().expect("published");
        assert!(page.is_published());
    }

    #[test]
    fn a_drawing_has_nowhere_to_come_from() {
        let body = Document::new(vec![Block::Figure {
            diagram: "flow".to_owned(),
            alt: "A flow".to_owned(),
            caption: None,
        }])
        .expect("a document");

        assert!(matches!(
            PageText::new("About", None, body),
            Err(ValidationError::UnknownDrawing { .. })
        ));
    }
}
