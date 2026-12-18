//! Rich text as a typed document of blocks, stored as JSON with the number of
//! its format. The server renders it; the block editor of a later phase will
//! edit the same documents.

use serde::{Deserialize, Serialize};

use crate::ValidationError;

/// Text within a block, with its emphasis and links.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Inline {
    Text { text: String },
    Strong { children: Vec<Inline> },
    Emphasis { children: Vec<Inline> },
    Code { text: String },
    Link { href: String, children: Vec<Inline> },
}

impl Inline {
    /// The text alone, without its emphasis.
    pub fn plain(inlines: &[Self]) -> String {
        let mut text = String::new();
        for inline in inlines {
            match inline {
                Self::Text { text: part } | Self::Code { text: part } => text.push_str(part),
                Self::Strong { children }
                | Self::Emphasis { children }
                | Self::Link { children, .. } => text.push_str(&Self::plain(children)),
            }
        }
        text
    }

    fn check(&self) -> Result<(), ValidationError> {
        match self {
            Self::Text { .. } | Self::Code { .. } => Ok(()),
            Self::Strong { children } | Self::Emphasis { children } => {
                children.iter().try_for_each(Self::check)
            }
            Self::Link { href, children } => {
                let safe = href.starts_with("https://")
                    || href.starts_with("http://")
                    || href.starts_with("mailto:")
                    || (href.starts_with('/') && !href.starts_with("//"))
                    || href.starts_with('#');
                if !safe {
                    return Err(ValidationError::InvalidLink { href: href.clone() });
                }
                children.iter().try_for_each(Self::check)
            }
        }
    }
}

/// A block of a document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Block {
    /// A section title: level 2, or 3 inside a section.
    Heading {
        level: u8,
        text: String,
    },
    Paragraph {
        children: Vec<Inline>,
    },
    List {
        ordered: bool,
        items: Vec<Vec<Inline>>,
    },
    /// Source code, coloured by the server when its language is known.
    Code {
        language: Option<String>,
        source: String,
    },
    /// One of the case study's drawings, by name.
    Figure {
        diagram: String,
        alt: String,
        caption: Option<String>,
    },
    Quote {
        children: Vec<Inline>,
    },
}

impl Block {
    fn check(&self) -> Result<(), ValidationError> {
        match self {
            Self::Heading { level, .. } if !(2..=3).contains(level) => {
                Err(ValidationError::HeadingLevel { level: *level })
            }
            Self::Paragraph { children } | Self::Quote { children } => {
                children.iter().try_for_each(Inline::check)
            }
            Self::List { items, .. } => items.iter().flatten().try_for_each(Inline::check),
            _ => Ok(()),
        }
    }
}

/// A document: its blocks, in reading order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Document {
    version: u16,
    blocks: Vec<Block>,
}

impl Document {
    /// The format written today. A change to the blocks that old documents
    /// cannot be read with raises it, and comes with a conversion.
    pub const VERSION: u16 = 1;

    /// # Errors
    ///
    /// [`ValidationError::Empty`] without blocks, and the error of the first
    /// block that breaks a rule (a heading level, an unsafe link).
    pub fn new(blocks: Vec<Block>) -> Result<Self, ValidationError> {
        Self {
            version: Self::VERSION,
            blocks,
        }
        .checked()
    }

    /// Checks a document read back from storage.
    ///
    /// # Errors
    ///
    /// [`ValidationError::DocumentVersion`] for a format this code does not
    /// know, and the errors of [`Document::new`].
    pub fn checked(self) -> Result<Self, ValidationError> {
        if self.version != Self::VERSION {
            return Err(ValidationError::DocumentVersion {
                version: self.version,
                expected: Self::VERSION,
            });
        }
        if self.blocks.is_empty() {
            return Err(ValidationError::Empty { field: "document" });
        }
        self.blocks.iter().try_for_each(Block::check)?;
        Ok(self)
    }

    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    /// The names of the drawings the document shows.
    pub fn diagrams(&self) -> impl Iterator<Item = &str> {
        self.blocks.iter().filter_map(|block| match block {
            Block::Figure { diagram, .. } => Some(diagram.as_str()),
            _ => None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(text: &str) -> Inline {
        Inline::Text {
            text: text.to_owned(),
        }
    }

    #[test]
    fn reads_back_from_json() {
        let document = Document::new(vec![
            Block::Heading {
                level: 2,
                text: "Context".to_owned(),
            },
            Block::Paragraph {
                children: vec![
                    text("A "),
                    Inline::Strong {
                        children: vec![text("bold")],
                    },
                    text(" move."),
                ],
            },
            Block::Code {
                language: Some("rust".to_owned()),
                source: "fn main() {}".to_owned(),
            },
        ])
        .expect("a valid document");

        let json = serde_json::to_string(&document).expect("serialised");
        let back: Document = serde_json::from_str(&json).expect("read back");

        assert_eq!(back.checked().expect("still valid"), document);
        assert!(json.contains(r#""type":"heading""#));
    }

    #[test]
    fn refuses_empty_documents_and_odd_headings() {
        assert!(Document::new(vec![]).is_err());
        assert!(
            Document::new(vec![Block::Heading {
                level: 1,
                text: "Title".to_owned()
            }])
            .is_err()
        );
    }

    #[test]
    fn refuses_links_a_browser_would_run() {
        for href in ["javascript:alert(1)", "//evil.example", "data:text/html,x"] {
            let document = Document::new(vec![Block::Paragraph {
                children: vec![Inline::Link {
                    href: href.to_owned(),
                    children: vec![text("here")],
                }],
            }]);
            assert!(document.is_err(), "{href}");
        }
    }

    #[test]
    fn plain_text_drops_the_emphasis() {
        let inlines = vec![
            text("Hello "),
            Inline::Emphasis {
                children: vec![text("you")],
            },
        ];
        assert_eq!(Inline::plain(&inlines), "Hello you");
    }
}
