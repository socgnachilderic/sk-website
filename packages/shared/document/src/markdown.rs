//! Texts written outside the editor (case studies, imported from files) are
//! Markdown read into a [`Document`] of blocks. Only what a block can hold is accepted: headings of level 2 and 3,
//! paragraphs, lists, quotes, fenced code, and drawings written as an image
//! alone on its line, `![what it shows](layers.svg "Caption")`, which name a
//! drawing that comes with the text. A level 2 heading keeps its section from the
//! public with `{.restricted}` (recruiters and the owner) or `{.private}`
//! (the owner only): `## The code {.restricted}`.

use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use sk_kernel::Visibility;

use crate::{Block, Document, DocumentError, Inline, web_runs};

/// Why a text cannot become a document.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum MarkdownError {
    #[error("{0} is not supported in a document")]
    Unsupported(&'static str),

    #[error("a drawing is an image alone on its line, named after a drawing file: {0}")]
    Figure(String),

    #[error(transparent)]
    Invalid(#[from] DocumentError),
}

/// Reads a Markdown text into a document.
///
/// # Errors
///
/// [`MarkdownError`] for what a block cannot hold (a level 1 heading, a
/// table, raw HTML), a malformed drawing, or a document the domain refuses.
pub fn to_document(markdown: &str) -> Result<Document, MarkdownError> {
    let mut reader = Reader::default();
    // Tables are recognised only to be refused, rather than kept as text.
    let options = Options::ENABLE_TABLES | Options::ENABLE_HEADING_ATTRIBUTES;

    for event in Parser::new_ext(markdown, options) {
        reader.read(event)?;
    }

    Ok(Document::new(reader.blocks)?)
}

/// Reads what a reader of the site writes: paragraphs, lists, quotes, links,
/// code, and formulas between `$$`. A line break is kept, and a web address
/// becomes a link.
///
/// # Errors
///
/// [`MarkdownError`] for what only the owner's texts hold (headings, images),
/// for raw HTML, and for a link that leads elsewhere than to the web.
pub fn to_comment(markdown: &str) -> Result<Document, MarkdownError> {
    let mut reader = Reader {
        is_comment: true,
        ..Reader::default()
    };
    let options = Options::ENABLE_TABLES | Options::ENABLE_MATH;

    for event in Parser::new_ext(markdown, options) {
        reader.read(event)?;
    }

    for block in &mut reader.blocks {
        match block {
            Block::Paragraph { children } | Block::Quote { children } => link_addresses(children),
            Block::List { items, .. } => items.iter_mut().for_each(link_addresses),
            _ => {}
        }
    }

    Ok(Document::new(reader.blocks)?)
}

/// Makes a link of each web address written in the text itself.
fn link_addresses(inlines: &mut Vec<Inline>) {
    let written = std::mem::take(inlines);

    for inline in written {
        match inline {
            Inline::Text { text } => inlines.extend(web_runs(&text).into_iter().map(|run| {
                let text = Inline::Text {
                    text: run.text.to_owned(),
                };

                if run.is_link {
                    Inline::Link {
                        href: run.text.to_owned(),
                        children: vec![text],
                    }
                } else {
                    text
                }
            })),
            Inline::Strong { mut children } => {
                link_addresses(&mut children);
                inlines.push(Inline::Strong { children });
            }
            Inline::Emphasis { mut children } => {
                link_addresses(&mut children);
                inlines.push(Inline::Emphasis { children });
            }
            Inline::Code { .. } | Inline::Link { .. } => inlines.push(inline),
        }
    }
}

/// An open element whose inline content is being gathered.
#[derive(Debug)]
enum Open {
    Strong,
    Emphasis,
    Link(String),
}

#[derive(Debug, Default)]
struct Reader {
    /// Whether a reader of the site wrote the text, not the owner.
    is_comment: bool,
    blocks: Vec<Block>,
    /// The inlines of the paragraph, heading or item being read, and the
    /// elements open within it.
    inlines: Vec<Inline>,
    open: Vec<(Open, Vec<Inline>)>,
    heading: Option<(u8, Visibility)>,
    list: Option<(bool, Vec<Vec<Inline>>)>,
    in_item: bool,
    quote: Option<Vec<Inline>>,
    code: Option<(Option<String>, String)>,
    image: Option<(String, String, String)>,
}

impl Reader {
    fn push(&mut self, inline: Inline) {
        match self.open.last_mut() {
            Some((_, children)) => children.push(inline),
            None => self.inlines.push(inline),
        }
    }

    fn text(&mut self, text: &str) {
        if let Some((_, _, alt)) = &mut self.image {
            alt.push_str(text);
            return;
        }

        if let Some((_, source)) = &mut self.code {
            source.push_str(text);
            return;
        }

        let siblings = match self.open.last_mut() {
            Some((_, children)) => children,
            None => &mut self.inlines,
        };

        if let Some(Inline::Text { text: previous }) = siblings.last_mut() {
            previous.push_str(text);
        } else {
            siblings.push(Inline::Text {
                text: text.to_owned(),
            });
        }
    }

    fn take_inlines(&mut self) -> Vec<Inline> {
        std::mem::take(&mut self.inlines)
    }

    fn read(&mut self, event: Event<'_>) -> Result<(), MarkdownError> {
        match event {
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag),
            Event::Text(text) => {
                self.text(&text);
                Ok(())
            }
            Event::Code(text) => {
                self.push(Inline::Code {
                    text: text.into_string(),
                });
                Ok(())
            }
            Event::SoftBreak | Event::HardBreak => {
                self.text(if self.is_comment { "\n" } else { " " });
                Ok(())
            }
            Event::Html(_) | Event::InlineHtml(_) => Err(MarkdownError::Unsupported("raw HTML")),
            Event::Rule => Err(MarkdownError::Unsupported("a horizontal rule")),
            Event::FootnoteReference(_) => Err(MarkdownError::Unsupported("a footnote")),
            Event::TaskListMarker(_) => Err(MarkdownError::Unsupported("a task list")),
            Event::DisplayMath(source) => {
                self.formula(&source);
                Ok(())
            }
            // A dollar alone is a price more often than a formula.
            Event::InlineMath(source) => {
                self.text(&format!("${source}$"));
                Ok(())
            }
        }
    }

    /// A formula is a block: the paragraph it stands in stops before it, and
    /// goes on after. Elsewhere it stays as written.
    fn formula(&mut self, source: &str) {
        if self.in_item || self.quote.is_some() || !self.open.is_empty() {
            self.text(&format!("$${source}$$"));
            return;
        }

        let before = self.take_inlines();

        if !Inline::plain(&before).trim().is_empty() {
            self.blocks.push(Block::Paragraph { children: before });
        }

        self.blocks.push(Block::Formula {
            source: source.trim().to_owned(),
            caption: None,
        });
    }

    fn start(&mut self, tag: Tag<'_>) -> Result<(), MarkdownError> {
        match tag {
            Tag::Heading { .. } if self.is_comment => {
                return Err(MarkdownError::Unsupported("a heading"));
            }
            Tag::Image { .. } if self.is_comment => {
                return Err(MarkdownError::Unsupported("an image"));
            }
            Tag::Link { ref dest_url, .. }
                if self.is_comment
                    && !dest_url.starts_with("https://")
                    && !dest_url.starts_with("http://") =>
            {
                return Err(DocumentError::InvalidLink {
                    href: dest_url.to_string(),
                }
                .into());
            }
            Tag::Paragraph => {}
            Tag::Heading {
                level,
                id,
                classes,
                attrs,
            } => {
                let level = match level {
                    HeadingLevel::H2 => 2,
                    HeadingLevel::H3 => 3,
                    _ => return Err(MarkdownError::Unsupported("a heading other than ## or ###")),
                };

                if id.is_some() || !attrs.is_empty() {
                    return Err(MarkdownError::Unsupported(
                        "a heading identifier or attribute",
                    ));
                }

                let visibility = match classes.as_slice() {
                    [] => Visibility::Public,
                    [class] if &**class == "restricted" => Visibility::Restricted,
                    [class] if &**class == "private" => Visibility::Private,
                    _ => {
                        return Err(MarkdownError::Unsupported(
                            "a heading class other than .restricted or .private",
                        ));
                    }
                };

                self.heading = Some((level, visibility));
            }
            Tag::BlockQuote(_) => self.quote = Some(Vec::new()),
            Tag::CodeBlock(kind) => {
                let language = match kind {
                    CodeBlockKind::Fenced(info) => {
                        info.split_whitespace().next().map(str::to_owned)
                    }
                    CodeBlockKind::Indented => None,
                };

                self.code = Some((language, String::new()));
            }
            Tag::List(start) => {
                if self.list.is_some() {
                    return Err(MarkdownError::Unsupported("a list within a list"));
                }

                self.list = Some((start.is_some(), Vec::new()));
            }
            Tag::Item => self.in_item = true,
            Tag::Emphasis => self.open.push((Open::Emphasis, Vec::new())),
            Tag::Strong => self.open.push((Open::Strong, Vec::new())),
            Tag::Link { dest_url, .. } => {
                self.open
                    .push((Open::Link(dest_url.into_string()), Vec::new()));
            }
            Tag::Image {
                dest_url, title, ..
            } => {
                self.image = Some((dest_url.into_string(), title.into_string(), String::new()));
            }
            Tag::Table(_) | Tag::TableHead | Tag::TableRow | Tag::TableCell => {
                return Err(MarkdownError::Unsupported("a table"));
            }
            _ => return Err(MarkdownError::Unsupported("this Markdown element")),
        }

        Ok(())
    }

    fn end(&mut self, tag: TagEnd) -> Result<(), MarkdownError> {
        match tag {
            TagEnd::Paragraph => self.end_paragraph()?,
            TagEnd::Heading(_) => {
                let (level, visibility) = self.heading.take().unwrap_or((2, Visibility::Public));
                let text = Inline::plain(&self.take_inlines());
                self.blocks.push(Block::Heading {
                    level,
                    text,
                    visibility,
                });
            }
            TagEnd::BlockQuote(_) => {
                let children = self.quote.take().unwrap_or_default();
                self.blocks.push(Block::Quote { children });
            }
            TagEnd::CodeBlock => {
                if let Some((language, source)) = self.code.take() {
                    self.blocks.push(Block::Code {
                        language,
                        source: source.trim_end().to_owned(),
                    });
                }
            }
            TagEnd::Item => {
                // A tight list item holds its inlines without a paragraph.
                let item = self.take_inlines();

                if let Some((_, items)) = &mut self.list {
                    items.push(item);
                }

                self.in_item = false;
            }
            TagEnd::List(_) => {
                if let Some((ordered, items)) = self.list.take() {
                    self.blocks.push(Block::List { ordered, items });
                }
            }
            TagEnd::Emphasis | TagEnd::Strong | TagEnd::Link => {
                if let Some((open, children)) = self.open.pop() {
                    self.push(match open {
                        Open::Strong => Inline::Strong { children },
                        Open::Emphasis => Inline::Emphasis { children },
                        Open::Link(href) => Inline::Link { href, children },
                    });
                }
            }
            TagEnd::Image => {
                if let Some((source, caption, alt)) = self.image.take() {
                    self.push(figure(&source, &caption, &alt)?);
                }
            }
            _ => {}
        }

        Ok(())
    }

    /// A paragraph is a block of its own, the text of a list item or a part
    /// of a quote; an image alone in it is a drawing.
    fn end_paragraph(&mut self) -> Result<(), MarkdownError> {
        if self.in_item {
            // A loose item: its paragraphs run on, one space apart.
            self.text(" ");
            return Ok(());
        }

        let children = self.take_inlines();

        // All of it was a formula.
        if self.is_comment && Inline::plain(&children).trim().is_empty() {
            return Ok(());
        }

        if let Some(quote) = &mut self.quote {
            if !quote.is_empty() {
                quote.push(Inline::Text {
                    text: " ".to_owned(),
                });
            }

            quote.extend(children);
            return Ok(());
        }

        let figures = children
            .iter()
            .filter(
                |inline| matches!(inline, Inline::Link { href, .. } if href.starts_with("figure:")),
            )
            .count();

        if figures == 0 {
            self.blocks.push(Block::Paragraph { children });
            return Ok(());
        }

        let blank =
            |inline: &Inline| matches!(inline, Inline::Text { text } if text.trim().is_empty());
        let mut rest = children.into_iter().filter(|inline| !blank(inline));

        match (rest.next(), rest.next()) {
            (Some(Inline::Link { href, children }), None) if figures == 1 => {
                let (diagram, caption) = decode_figure(&href);
                self.blocks.push(Block::Figure {
                    diagram,
                    alt: Inline::plain(&children),
                    caption,
                });
                Ok(())
            }
            _ => Err(MarkdownError::Figure(
                "an image must stand alone on its line".to_owned(),
            )),
        }
    }
}

/// An image is held as a link of the `figure:` scheme until its paragraph
/// ends, carrying the drawing's name and caption.
fn figure(source: &str, caption: &str, alt: &str) -> Result<Inline, MarkdownError> {
    let name = source
        .strip_suffix(".svg")
        .filter(|name| !name.contains('/'))
        .ok_or_else(|| MarkdownError::Figure(source.to_owned()))?;

    if alt.trim().is_empty() {
        return Err(MarkdownError::Figure(format!(
            "{source} needs a text saying what it shows"
        )));
    }

    Ok(Inline::Link {
        href: format!("figure:{name}\u{1f}{caption}"),
        children: vec![Inline::Text {
            text: alt.trim().to_owned(),
        }],
    })
}

fn decode_figure(href: &str) -> (String, Option<String>) {
    let rest = href.trim_start_matches("figure:");
    let (name, caption) = rest.split_once('\u{1f}').unwrap_or((rest, ""));
    let caption = caption.trim();
    (
        name.to_owned(),
        (!caption.is_empty()).then(|| caption.to_owned()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_section_is_kept_from_the_public_by_its_heading_class() {
        let document = to_document(
            "## Context\n\nFor all.\n\n## The code {.restricted}\n\nFor recruiters.\n\n\
             ## Notes {.private}\n\nFor the owner.\n",
        )
        .expect("a document");
        let visibilities: Vec<Visibility> = document
            .blocks()
            .iter()
            .filter_map(|block| match block {
                Block::Heading { visibility, .. } => Some(*visibility),
                _ => None,
            })
            .collect();

        assert_eq!(
            visibilities,
            [
                Visibility::Public,
                Visibility::Restricted,
                Visibility::Private
            ]
        );
        assert!(matches!(
            document.blocks()[2],
            Block::Heading { ref text, .. } if text == "The code"
        ));
    }

    #[test]
    fn other_heading_attributes_are_refused() {
        for markdown in [
            "## Context {#anchor}\n",
            "## Context {.secret}\n",
            "## Context {lang=fr}\n",
        ] {
            assert!(
                matches!(to_document(markdown), Err(MarkdownError::Unsupported(_))),
                "{markdown}"
            );
        }

        assert_eq!(
            to_document("## Context\n\n### Detail {.restricted}\n"),
            Err(MarkdownError::Invalid(DocumentError::SubsectionVisibility))
        );
    }

    fn text(text: &str) -> Inline {
        Inline::Text {
            text: text.to_owned(),
        }
    }

    #[test]
    fn reads_the_blocks_of_a_case_study() {
        let document = to_document(
            "## Context\n\nA **bold** move, see [the code](https://github.com/x).\n\n\
             ### Detail\n\n- one\n- `two`\n\n1. first\n2. second\n\n\
             > Make it work, then right.\n\n\
             ```rust\nfn main() {}\n```\n\n\
             ![Layers of the system](layers.svg \"The layers\")\n",
        )
        .expect("a document");

        assert_eq!(
            document.blocks(),
            [
                Block::Heading {
                    level: 2,
                    text: "Context".to_owned(),
                    visibility: Visibility::Public
                },
                Block::Paragraph {
                    children: vec![
                        text("A "),
                        Inline::Strong {
                            children: vec![text("bold")]
                        },
                        text(" move, see "),
                        Inline::Link {
                            href: "https://github.com/x".to_owned(),
                            children: vec![text("the code")]
                        },
                        text("."),
                    ]
                },
                Block::Heading {
                    level: 3,
                    text: "Detail".to_owned(),
                    visibility: Visibility::Public
                },
                Block::List {
                    ordered: false,
                    items: vec![
                        vec![text("one")],
                        vec![Inline::Code {
                            text: "two".to_owned()
                        }]
                    ]
                },
                Block::List {
                    ordered: true,
                    items: vec![vec![text("first")], vec![text("second")]]
                },
                Block::Quote {
                    children: vec![text("Make it work, then right.")]
                },
                Block::Code {
                    language: Some("rust".to_owned()),
                    source: "fn main() {}".to_owned()
                },
                Block::Figure {
                    diagram: "layers".to_owned(),
                    alt: "Layers of the system".to_owned(),
                    caption: Some("The layers".to_owned())
                },
            ]
        );
    }

    #[test]
    fn refuses_what_a_block_cannot_hold() {
        for markdown in [
            "# Title\n",
            "<div>html</div>\n",
            "| a | b |\n|---|---|\n| 1 | 2 |\n",
            "Text ![inline](a.svg) here.\n",
            "![](a.svg)\n",
            "![photo](https://example.com/a.png)\n",
            "[click](javascript:alert(1))\n",
        ] {
            assert!(to_document(markdown).is_err(), "{markdown}");
        }
    }

    #[test]
    fn a_comment_holds_text_links_code_and_formulas() {
        let document = to_comment(
            "Look at https://example.com/a, line one\nline two: $$x^2$$ for $5.\n\n\
             ```rust\nlet a = 1;\n```\n\n- `Vec<T>`\n",
        )
        .expect("a comment");

        assert_eq!(
            document.blocks(),
            [
                Block::Paragraph {
                    children: vec![
                        text("Look at "),
                        Inline::Link {
                            href: "https://example.com/a".to_owned(),
                            children: vec![text("https://example.com/a")]
                        },
                        text(", line one\nline two: "),
                    ]
                },
                Block::Formula {
                    source: "x^2".to_owned(),
                    caption: None
                },
                Block::Paragraph {
                    children: vec![text(" for $5.")]
                },
                Block::Code {
                    language: Some("rust".to_owned()),
                    source: "let a = 1;".to_owned()
                },
                Block::List {
                    ordered: false,
                    items: vec![vec![Inline::Code {
                        text: "Vec<T>".to_owned()
                    }]]
                },
            ]
        );
    }

    #[test]
    fn a_comment_holds_neither_images_nor_html() {
        for markdown in [
            "![a cat](https://example.com/cat.png)",
            "![a cat](cat.svg)",
            "<script>alert(1)</script>",
            "Hello <b>you</b>",
            "## Title",
            "| a |\n|---|\n| 1 |",
            "[click](javascript:alert(1))",
            "[here](/fr/admin)",
            "",
        ] {
            assert!(to_comment(markdown).is_err(), "{markdown}");
        }
    }

    #[test]
    fn a_soft_line_break_is_a_space() {
        let document = to_document("one\ntwo\n").expect("a document");
        assert_eq!(
            document.blocks(),
            [Block::Paragraph {
                children: vec![text("one two")]
            }]
        );
    }
}
