//! The document, its blocks and their inline text.

use serde::{Deserialize, Serialize};
use sk_kernel::{Actor, Visibility};

use crate::{DocumentError, ImageName};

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

    fn check(&self) -> Result<(), DocumentError> {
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
                    return Err(DocumentError::InvalidLink { href: href.clone() });
                }

                children.iter().try_for_each(Self::check)
            }
        }
    }
}

/// What a callout says to the reader.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tone {
    /// Something worth knowing, beside the text.
    Note,
    /// A mistake to avoid.
    Warning,
    /// Something to try.
    Exercise,
}

impl Tone {
    pub const ALL: [Self; 3] = [Self::Note, Self::Warning, Self::Exercise];

    pub fn code(self) -> &'static str {
        match self {
            Self::Note => "note",
            Self::Warning => "warning",
            Self::Exercise => "exercise",
        }
    }
}

/// A moment of a timeline.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Step {
    /// The date or the period, as it reads: `2024`, `March 2025`.
    pub when: String,
    pub what: String,
}

/// A block of a document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Block {
    /// A section title: level 2, or 3 inside a section. A level 2 heading
    /// may keep its whole section, up to the next one, from some readers.
    Heading {
        level: u8,
        text: String,
        #[serde(default, skip_serializing_if = "is_public")]
        visibility: Visibility,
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
    /// One of the drawings that come with the document, by name.
    Figure {
        diagram: String,
        alt: String,
        caption: Option<String>,
    },
    /// An image kept by the media store, by name, with its size in pixels
    /// so the page keeps its place before it arrives.
    Image {
        image: ImageName,
        alt: String,
        caption: Option<String>,
        width: u32,
        height: u32,
    },
    Quote {
        children: Vec<Inline>,
    },
    /// Paragraphs set apart from the text.
    Callout {
        tone: Tone,
        paragraphs: Vec<Vec<Inline>>,
    },
    /// A formula in LaTeX, drawn by the server as `MathML`.
    Formula {
        source: String,
        caption: Option<String>,
    },
    /// A figure or a diagram in Typst, drawn by the server as SVG.
    Drawing {
        source: String,
        alt: String,
        caption: Option<String>,
    },
    /// A figure that sums a result up: `-40 %`, and what it measures.
    KeyFigure {
        value: String,
        label: String,
    },
    /// A technical decision: what was chosen, why, and what was not.
    Decision {
        choice: String,
        reason: String,
        alternatives: Option<String>,
    },
    /// The same thing before the work, and after.
    BeforeAfter {
        before: String,
        after: String,
    },
    Timeline {
        steps: Vec<Step>,
    },
    /// A technology of the portfolio, by its slug, and what it did here.
    Technology {
        technology: String,
        note: Option<String>,
    },
}

impl Block {
    fn check(&self) -> Result<(), DocumentError> {
        match self {
            Self::Heading { level, .. } if !(2..=3).contains(level) => {
                Err(DocumentError::HeadingLevel { level: *level })
            }
            Self::Heading {
                level: 3,
                visibility,
                ..
            } if !visibility.is_public() => Err(DocumentError::SubsectionVisibility),
            Self::Paragraph { children } | Self::Quote { children } => {
                children.iter().try_for_each(Inline::check)
            }
            Self::List { items, .. }
            | Self::Callout {
                paragraphs: items, ..
            } => items.iter().flatten().try_for_each(Inline::check),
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
    /// [`DocumentError::Empty`] without blocks, and the error of the first
    /// block that breaks a rule (a heading level, an unsafe link).
    pub fn new(blocks: Vec<Block>) -> Result<Self, DocumentError> {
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
    /// [`DocumentError::DocumentVersion`] for a format this code does not
    /// know, and the errors of [`Document::new`].
    pub fn checked(self) -> Result<Self, DocumentError> {
        if self.version != Self::VERSION {
            return Err(DocumentError::Version {
                version: self.version,
                expected: Self::VERSION,
            });
        }

        if self.blocks.is_empty() {
            return Err(DocumentError::Empty);
        }

        self.blocks.iter().try_for_each(Block::check)?;
        Ok(self)
    }

    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    /// The same document with other blocks, made from its own.
    pub(crate) fn with_blocks(&self, blocks: Vec<Block>) -> Self {
        Self {
            version: self.version,
            blocks,
        }
    }

    /// The document as `actor` may read it: the sections kept from them are
    /// left out, as if they had never been written.
    #[must_use]
    pub fn seen_by(&self, actor: &Actor) -> Self {
        let mut shown = true;
        let blocks = self
            .blocks
            .iter()
            .filter(|block| {
                if let Block::Heading {
                    level: 2,
                    visibility,
                    ..
                } = block
                {
                    shown = visibility.admits(actor);
                }

                shown
            })
            .cloned()
            .collect();
        self.with_blocks(blocks)
    }

    /// The names of the drawings the document shows.
    pub fn diagrams(&self) -> impl Iterator<Item = &str> {
        self.blocks.iter().filter_map(|block| match block {
            Block::Figure { diagram, .. } => Some(diagram.as_str()),
            _ => None,
        })
    }
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde hands fields over by reference"
)]
fn is_public(visibility: &Visibility) -> bool {
    visibility.is_public()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(text: &str) -> Inline {
        Inline::Text {
            text: text.to_owned(),
        }
    }

    fn heading(level: u8, title: &str, visibility: Visibility) -> Block {
        Block::Heading {
            level,
            text: title.to_owned(),
            visibility,
        }
    }

    fn paragraph(words: &str) -> Block {
        Block::Paragraph {
            children: vec![text(words)],
        }
    }

    #[test]
    fn a_section_kept_from_a_reader_is_left_out_whole() {
        let document = Document::new(vec![
            heading(2, "Context", Visibility::Public),
            paragraph("for everyone"),
            heading(2, "Code", Visibility::Restricted),
            heading(3, "The engine", Visibility::Public),
            paragraph("for recruiters"),
            heading(2, "Notes", Visibility::Private),
            paragraph("for the owner"),
            heading(2, "Outcome", Visibility::Public),
        ])
        .expect("a valid document");
        let recruiter = Actor::Account {
            id: uuid::Uuid::nil(),
            grants: vec![sk_kernel::Grant::Recruiter],
        };
        let titles = |document: Document| -> Vec<String> {
            document
                .blocks()
                .iter()
                .filter_map(|block| match block {
                    Block::Heading { text, .. } => Some(text.clone()),
                    _ => None,
                })
                .collect()
        };

        assert_eq!(
            titles(document.seen_by(&Actor::Visitor)),
            ["Context", "Outcome"]
        );
        assert_eq!(
            titles(document.seen_by(&recruiter)),
            ["Context", "Code", "The engine", "Outcome"]
        );
        assert_eq!(document.seen_by(&Actor::Visitor).blocks().len(), 3);
    }

    #[test]
    fn only_a_section_is_kept_from_readers() {
        let subsection = Document::new(vec![
            heading(2, "Context", Visibility::Public),
            heading(3, "Detail", Visibility::Restricted),
        ]);

        assert_eq!(subsection, Err(DocumentError::SubsectionVisibility));
    }

    #[test]
    fn an_older_heading_reads_as_public() {
        let block: Block =
            serde_json::from_str(r#"{"type":"heading","level":2,"text":"Context"}"#).expect("read");

        assert_eq!(block, heading(2, "Context", Visibility::Public));
        assert!(
            !serde_json::to_string(&block)
                .expect("written")
                .contains("visibility")
        );
    }

    #[test]
    fn reads_back_from_json() {
        let document = Document::new(vec![
            Block::Heading {
                level: 2,
                text: "Context".to_owned(),
                visibility: Visibility::Public,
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
        assert!(Document::new(vec![heading(1, "Title", Visibility::Public)]).is_err());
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
    fn a_callout_follows_safe_links_only() {
        let callout = |href: &str| {
            Document::new(vec![Block::Callout {
                tone: Tone::Warning,
                paragraphs: vec![
                    vec![text("Mind this.")],
                    vec![Inline::Link {
                        href: href.to_owned(),
                        children: vec![text("here")],
                    }],
                ],
            }])
        };

        assert!(callout("/en/method").is_ok());
        assert!(callout("javascript:alert(1)").is_err());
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
