use serde::{Deserialize, Serialize};
use sk_document::{Block, Inline};

/// A block of a document, ready to show: what the browser cannot work out by
/// itself (the colours of code, the drawings) comes done from the server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum BlockView {
    Heading {
        level: u8,
        text: String,
        anchor: String,
        /// `restricted` or `private` when the section is kept from the
        /// public; only those it is meant for receive it.
        kept: Option<String>,
    },
    Paragraph(Vec<Inline>),
    List {
        ordered: bool,
        items: Vec<Vec<Inline>>,
    },
    /// Code coloured by the server: escaped HTML spans.
    Code {
        language: Option<String>,
        html: String,
    },
    /// An SVG drawing, put as is in the page.
    Figure {
        svg: String,
        alt: String,
        caption: Option<String>,
    },
    /// An image of the media store, served by the site.
    Image {
        src: String,
        alt: String,
        caption: Option<String>,
        width: u32,
        height: u32,
    },
    Quote(Vec<Inline>),
    /// A formula, as `MathML`.
    Formula {
        mathml: String,
        caption: Option<String>,
    },
    /// A figure drawn from its source: as large as its content.
    Drawing {
        svg: String,
        alt: String,
        caption: Option<String>,
    },
    /// A callout or a block of a case study: shown as it is written.
    Plain(Block),
    Technology(TechnologyCard),
}

/// A technology of the portfolio, and what it did here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct TechnologyCard {
    pub(crate) slug: String,
    pub(crate) name: String,
    pub(crate) note: Option<String>,
    /// How many projects of its page the reader may see: none, no link.
    pub(crate) projects: usize,
}

/// An anchor for a heading: its words, lowercase, joined by hyphens.
#[cfg(any(test, feature = "ssr"))]
pub(super) fn anchor(text: &str) -> String {
    let mut anchor = String::new();

    for word in text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
    {
        if !anchor.is_empty() {
            anchor.push('-');
        }

        anchor.extend(word.chars().flat_map(char::to_lowercase));
    }

    anchor
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_anchor_keeps_the_words_only() {
        assert_eq!(
            anchor("Décisions et alternatives"),
            "décisions-et-alternatives"
        );
        assert_eq!(anchor("  Why  Rust? "), "why-rust");
    }
}
