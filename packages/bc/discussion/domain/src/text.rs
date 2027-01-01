use sk_document::markdown::to_comment;
use sk_document::{Block, Document, Inline};

use crate::ValidationError;

/// What a comment says, in Markdown restricted to text, lists, quotes,
/// links, code and formulas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommentText {
    source: String,
    document: Document,
}

impl CommentText {
    pub const MOST: usize = 5000;

    /// # Errors
    ///
    /// [`ValidationError`] when it is blank, too long, or holds what a
    /// comment does not (an image, HTML, a heading).
    pub fn new(source: &str) -> Result<Self, ValidationError> {
        let source = source.trim().replace("\r\n", "\n");

        if source.is_empty() {
            return Err(ValidationError::Empty);
        }

        if source.chars().count() > Self::MOST {
            return Err(ValidationError::TooLong { most: Self::MOST });
        }

        let document = to_comment(&source)?;
        Ok(Self { source, document })
    }

    /// Reads back a text that was accepted once. One that today's rules
    /// refuse is shown as it was typed.
    pub fn restore(source: String) -> Self {
        let document = to_comment(&source).unwrap_or_else(|_| as_typed(&source));
        Self { source, document }
    }

    /// What its author typed.
    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn document(&self) -> &Document {
        &self.document
    }
}

fn as_typed(source: &str) -> Document {
    Document::new(vec![Block::Paragraph {
        children: vec![Inline::Text {
            text: source.to_owned(),
        }],
    }])
    .expect("a paragraph of plain text breaks no rule")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_comment_is_neither_blank_nor_endless() {
        assert_eq!(CommentText::new(" \n "), Err(ValidationError::Empty));
        assert_eq!(
            CommentText::new(&"a".repeat(CommentText::MOST + 1)),
            Err(ValidationError::TooLong {
                most: CommentText::MOST
            })
        );
        assert!(CommentText::new(&"é".repeat(CommentText::MOST)).is_ok());
    }

    #[test]
    fn a_text_the_rules_no_longer_accept_is_still_read() {
        let html = "<b>once</b>";

        assert!(CommentText::new(html).is_err());
        assert_eq!(CommentText::restore(html.to_owned()).source(), html);
    }
}
