//! The editor's blocks: a document cut into what one keystroke works on.
//! A list becomes one block per item, so each item is edited like a
//! paragraph; saving puts consecutive items back into one list. Every block
//! has an identifier that lives as long as its element on screen.

use sk_document::{Block, Document, DocumentError, ImageName, Inline, Tone};
use sk_kernel::Visibility;

use super::fields::{self, FieldKind};

/// What a block of text is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TextKind {
    Paragraph,
    /// A section title, level 2, or 3 inside a section. A level 2 title may
    /// keep its section from some readers.
    Heading {
        level: u8,
        visibility: Visibility,
    },
    /// One item of a list; consecutive items of the same kind make a list.
    Item {
        ordered: bool,
    },
    Quote,
    /// A paragraph of a callout; consecutive ones of a tone make one.
    Callout(Tone),
}

/// What a block holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Content {
    Text {
        kind: TextKind,
        inlines: Vec<Inline>,
    },
    Code {
        language: Option<String>,
        source: String,
    },
    /// A drawing that comes with the document: shown, never edited here.
    Figure {
        diagram: String,
        alt: String,
        caption: Option<String>,
    },
    /// An image the owner sent: its text alternative and caption are
    /// written here.
    Image(Picture),
    /// A block written in fields of its own, kept as the document has it:
    /// a formula, a figure, a block of a case study.
    Fields(Block),
}

/// An image of the media store, as a block shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Picture {
    pub(crate) image: ImageName,
    pub(crate) alt: String,
    pub(crate) caption: Option<String>,
    pub(crate) width: u32,
    pub(crate) height: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct EditBlock {
    pub(crate) id: u32,
    pub(crate) content: Content,
}

impl EditBlock {
    pub(crate) fn text(id: u32, kind: TextKind, inlines: Vec<Inline>) -> Self {
        Self {
            id,
            content: Content::Text { kind, inlines },
        }
    }

    pub(crate) fn paragraph(id: u32) -> Self {
        Self::text(id, TextKind::Paragraph, Vec::new())
    }

    /// Its kind of text, for a block of text.
    pub(crate) fn text_kind(&self) -> Option<TextKind> {
        match self.content {
            Content::Text { kind, .. } => Some(kind),
            _ => None,
        }
    }

    pub(crate) fn inlines(&self) -> &[Inline] {
        match &self.content {
            Content::Text { inlines, .. } => inlines,
            _ => &[],
        }
    }
}

/// Hands out the identifiers of new blocks.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Ids(u32);

impl Ids {
    pub(crate) fn next(&mut self) -> u32 {
        self.0 += 1;
        self.0
    }
}

fn plain(text: &str) -> Vec<Inline> {
    if text.is_empty() {
        Vec::new()
    } else {
        vec![Inline::Text {
            text: text.to_owned(),
        }]
    }
}

/// The blocks of `document`, to edit.
pub(crate) fn blocks_of(document: &Document, ids: &mut Ids) -> Vec<EditBlock> {
    let mut blocks = Vec::new();

    for block in document.blocks() {
        match block {
            Block::Heading {
                level,
                text,
                visibility,
            } => blocks.push(EditBlock::text(
                ids.next(),
                TextKind::Heading {
                    level: *level,
                    visibility: *visibility,
                },
                plain(text),
            )),
            Block::Paragraph { children } => blocks.push(EditBlock::text(
                ids.next(),
                TextKind::Paragraph,
                children.clone(),
            )),
            Block::List { ordered, items } => {
                for item in items {
                    blocks.push(EditBlock::text(
                        ids.next(),
                        TextKind::Item { ordered: *ordered },
                        item.clone(),
                    ));
                }
            }
            Block::Quote { children } => {
                blocks.push(EditBlock::text(
                    ids.next(),
                    TextKind::Quote,
                    children.clone(),
                ));
            }
            Block::Code { language, source } => blocks.push(EditBlock {
                id: ids.next(),
                content: Content::Code {
                    language: language.clone(),
                    source: source.clone(),
                },
            }),
            Block::Figure {
                diagram,
                alt,
                caption,
            } => blocks.push(EditBlock {
                id: ids.next(),
                content: Content::Figure {
                    diagram: diagram.clone(),
                    alt: alt.clone(),
                    caption: caption.clone(),
                },
            }),
            Block::Image {
                image,
                alt,
                caption,
                width,
                height,
            } => blocks.push(EditBlock {
                id: ids.next(),
                content: Content::Image(Picture {
                    image: image.clone(),
                    alt: alt.clone(),
                    caption: caption.clone(),
                    width: *width,
                    height: *height,
                }),
            }),
            Block::Callout { tone, paragraphs } => {
                for paragraph in paragraphs {
                    blocks.push(EditBlock::text(
                        ids.next(),
                        TextKind::Callout(*tone),
                        paragraph.clone(),
                    ));
                }
            }
            Block::Formula { .. }
            | Block::Drawing { .. }
            | Block::KeyFigure { .. }
            | Block::Decision { .. }
            | Block::BeforeAfter { .. }
            | Block::Timeline { .. }
            | Block::Technology { .. } => blocks.push(EditBlock {
                id: ids.next(),
                content: Content::Fields(block.clone()),
            }),
        }
    }

    if blocks.is_empty() {
        blocks.push(EditBlock::paragraph(ids.next()));
    }

    blocks
}

/// The document the blocks write. Blocks left empty are dropped; with
/// nothing left, the document is one empty paragraph.
///
/// # Errors
///
/// The [`DocumentError`] of a rule the blocks break, such as a link a
/// browser would run.
pub(crate) fn document_of(blocks: &[EditBlock]) -> Result<Document, DocumentError> {
    let mut written: Vec<Block> = Vec::new();

    for block in blocks {
        match &block.content {
            Content::Text { kind, inlines } => {
                let inlines = normalized(inlines.clone());

                if inlines.is_empty() {
                    continue;
                }

                match *kind {
                    TextKind::Paragraph => written.push(Block::Paragraph { children: inlines }),
                    TextKind::Quote => written.push(Block::Quote { children: inlines }),
                    TextKind::Heading { level, visibility } => {
                        let text = Inline::plain(&inlines).trim().to_owned();

                        if !text.is_empty() {
                            written.push(Block::Heading {
                                level,
                                text,
                                visibility,
                            });
                        }
                    }
                    TextKind::Item { ordered } => match written.last_mut() {
                        Some(Block::List {
                            ordered: same,
                            items,
                        }) if *same == ordered => items.push(inlines),
                        _ => written.push(Block::List {
                            ordered,
                            items: vec![inlines],
                        }),
                    },
                    TextKind::Callout(tone) => match written.last_mut() {
                        Some(Block::Callout {
                            tone: same,
                            paragraphs,
                        }) if *same == tone => paragraphs.push(inlines),
                        _ => written.push(Block::Callout {
                            tone,
                            paragraphs: vec![inlines],
                        }),
                    },
                }
            }
            Content::Code { language, source } => {
                if !source.trim().is_empty() {
                    written.push(Block::Code {
                        language: language
                            .as_deref()
                            .map(str::trim)
                            .filter(|language| !language.is_empty())
                            .map(str::to_owned),
                        source: source.clone(),
                    });
                }
            }
            Content::Figure {
                diagram,
                alt,
                caption,
            } => written.push(Block::Figure {
                diagram: diagram.clone(),
                alt: alt.clone(),
                caption: caption.clone(),
            }),
            Content::Image(picture) => written.push(Block::Image {
                image: picture.image.clone(),
                alt: picture.alt.trim().to_owned(),
                caption: picture
                    .caption
                    .as_deref()
                    .map(str::trim)
                    .filter(|caption| !caption.is_empty())
                    .map(str::to_owned),
                width: picture.width,
                height: picture.height,
            }),
            Content::Fields(block) => written.extend(fields::tidy(block)),
        }
    }

    if written.is_empty() {
        written.push(Block::Paragraph {
            children: Vec::new(),
        });
    }

    Document::new(written)
}

/// How many characters of text the inlines hold.
pub(crate) fn text_len(inlines: &[Inline]) -> usize {
    Inline::plain(inlines).chars().count()
}

/// The inlines with adjacent texts joined and empty parts dropped.
pub(crate) fn normalized(inlines: Vec<Inline>) -> Vec<Inline> {
    let mut out: Vec<Inline> = Vec::new();

    for inline in inlines {
        let inline = match inline {
            Inline::Strong { children } => Inline::Strong {
                children: normalized(children),
            },
            Inline::Emphasis { children } => Inline::Emphasis {
                children: normalized(children),
            },
            Inline::Link { href, children } => Inline::Link {
                href,
                children: normalized(children),
            },
            other => other,
        };

        let empty = match &inline {
            Inline::Text { text } | Inline::Code { text } => text.is_empty(),
            Inline::Strong { children }
            | Inline::Emphasis { children }
            | Inline::Link { children, .. } => children.is_empty(),
        };

        if empty {
            continue;
        }

        match (out.last_mut(), inline) {
            (Some(Inline::Text { text: before }), Inline::Text { text }) => before.push_str(&text),
            (Some(Inline::Strong { children: before }), Inline::Strong { children })
            | (Some(Inline::Emphasis { children: before }), Inline::Emphasis { children }) => {
                before.extend(children);
                *before = normalized(std::mem::take(before));
            }
            (_, inline) => out.push(inline),
        }
    }

    out
}

/// The inlines cut at `offset` characters of text: what comes before, and
/// what comes after, each keeping its emphasis and links.
pub(crate) fn split(inlines: &[Inline], offset: usize) -> (Vec<Inline>, Vec<Inline>) {
    let mut before = Vec::new();
    let mut after = Vec::new();
    let mut left = offset;

    for inline in inlines {
        let length = text_len(std::slice::from_ref(inline));

        if left >= length {
            before.push(inline.clone());
            left -= length;
            continue;
        }

        if left == 0 {
            after.push(inline.clone());
            continue;
        }

        match inline {
            Inline::Text { text } | Inline::Code { text } => {
                let cut = text
                    .char_indices()
                    .nth(left)
                    .map_or(text.len(), |(at, _)| at);
                let (head, tail) = text.split_at(cut);
                let rebuild = |part: &str| match inline {
                    Inline::Code { .. } => Inline::Code {
                        text: part.to_owned(),
                    },
                    _ => Inline::Text {
                        text: part.to_owned(),
                    },
                };
                before.push(rebuild(head));
                after.push(rebuild(tail));
            }
            Inline::Strong { children } => {
                let (head, tail) = split(children, left);
                before.push(Inline::Strong { children: head });
                after.push(Inline::Strong { children: tail });
            }
            Inline::Emphasis { children } => {
                let (head, tail) = split(children, left);
                before.push(Inline::Emphasis { children: head });
                after.push(Inline::Emphasis { children: tail });
            }
            Inline::Link { href, children } => {
                let (head, tail) = split(children, left);
                before.push(Inline::Link {
                    href: href.clone(),
                    children: head,
                });
                after.push(Inline::Link {
                    href: href.clone(),
                    children: tail,
                });
            }
        }

        left = 0;
    }

    (normalized(before), normalized(after))
}

/// The inlines with the range from `start` to `end` characters given to
/// `wrap`, which answers what stands in its place.
fn rewrapped(
    inlines: &[Inline],
    start: usize,
    end: usize,
    wrap: impl FnOnce(Vec<Inline>) -> Vec<Inline>,
) -> Vec<Inline> {
    let (mut out, rest) = split(inlines, start);
    let (middle, after) = split(&rest, end.saturating_sub(start));
    out.extend(wrap(middle));
    out.extend(after);
    normalized(out)
}

/// The inlines with only the links the site follows: another page's text,
/// pasted in, may carry others; their text stays.
pub(crate) fn safe_links(inlines: Vec<Inline>) -> Vec<Inline> {
    let follows = |href: &str| {
        Document::new(vec![Block::Paragraph {
            children: vec![Inline::Link {
                href: href.to_owned(),
                children: Vec::new(),
            }],
        }])
        .is_ok()
    };
    inlines
        .into_iter()
        .flat_map(|inline| match inline {
            Inline::Link { href, children } if !follows(&href) => safe_links(children),
            Inline::Link { href, children } => vec![Inline::Link {
                href,
                children: safe_links(children),
            }],
            Inline::Strong { children } => vec![Inline::Strong {
                children: safe_links(children),
            }],
            Inline::Emphasis { children } => vec![Inline::Emphasis {
                children: safe_links(children),
            }],
            other => vec![other],
        })
        .collect()
}

/// The inlines without their links, the linked text kept.
fn unlinked(inlines: Vec<Inline>) -> Vec<Inline> {
    inlines
        .into_iter()
        .flat_map(|inline| match inline {
            Inline::Link { children, .. } => unlinked(children),
            Inline::Strong { children } => vec![Inline::Strong {
                children: unlinked(children),
            }],
            Inline::Emphasis { children } => vec![Inline::Emphasis {
                children: unlinked(children),
            }],
            other => vec![other],
        })
        .collect()
}

/// The range turned into code, or back into text when it is code already.
pub(crate) fn toggle_code(inlines: &[Inline], start: usize, end: usize) -> Vec<Inline> {
    rewrapped(inlines, start, end, |middle| match middle.as_slice() {
        [Inline::Code { text }] => vec![Inline::Text { text: text.clone() }],
        _ => vec![Inline::Code {
            text: Inline::plain(&middle),
        }],
    })
}

/// The range linked to `href`, or unlinked when there is none.
pub(crate) fn link(
    inlines: &[Inline],
    start: usize,
    end: usize,
    href: Option<&str>,
) -> Vec<Inline> {
    rewrapped(inlines, start, end, |middle| {
        let middle = unlinked(middle);

        match href {
            Some(href) => vec![Inline::Link {
                href: href.to_owned(),
                children: middle,
            }],
            None => middle,
        }
    })
}

/// The address of the link the range sits in, if any.
pub(crate) fn link_at(inlines: &[Inline], start: usize) -> Option<String> {
    let mut left = start;

    for inline in inlines {
        let length = text_len(std::slice::from_ref(inline));

        if left < length || (left == length && length > 0 && left == start) {
            return match inline {
                Inline::Link { href, .. } => Some(href.clone()),
                Inline::Strong { children } | Inline::Emphasis { children } => {
                    link_at(children, left)
                }
                _ => None,
            };
        }

        left -= length;
    }

    None
}

/// What a Markdown habit typed at the start of an empty block turns it
/// into: `# `, `## `, `- `, `* `, `1. `, `> `, `$$`, or ```` ``` ````.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shortcut {
    Text(TextKind),
    Code,
    Fields(FieldKind),
}

/// The shortcut `text` starts with, and how many characters it spans.
pub(crate) fn shortcut(text: &str) -> Option<(Shortcut, usize)> {
    let heading = |level| {
        Shortcut::Text(TextKind::Heading {
            level,
            visibility: Visibility::Public,
        })
    };
    // Whitespace typed in a browser may be a no-break space.
    let text = text.replace('\u{a0}', " ");
    [
        ("## ", heading(3)),
        ("# ", heading(2)),
        ("- ", Shortcut::Text(TextKind::Item { ordered: false })),
        ("* ", Shortcut::Text(TextKind::Item { ordered: false })),
        ("1. ", Shortcut::Text(TextKind::Item { ordered: true })),
        ("> ", Shortcut::Text(TextKind::Quote)),
        ("```", Shortcut::Code),
        ("$$", Shortcut::Fields(FieldKind::Formula)),
    ]
    .into_iter()
    .find(|(prefix, _)| text.starts_with(prefix))
    .map(|(prefix, shortcut)| (shortcut, prefix.chars().count()))
}

/// The elements a block of text is drawn with, those of the published
/// page: the list or quote around it, if any, then the element holding its
/// text. The editor draws one list per item, which reads as one list.
pub(crate) fn elements(kind: TextKind) -> (Option<&'static str>, &'static str) {
    match kind {
        TextKind::Paragraph => (None, "p"),
        TextKind::Heading { level: 2, .. } => (None, "h2"),
        TextKind::Heading { .. } => (None, "h3"),
        TextKind::Item { ordered: false } => (Some("ul"), "li"),
        TextKind::Item { ordered: true } => (Some("ol"), "li"),
        TextKind::Quote => (Some("blockquote"), "p"),
        TextKind::Callout(_) => (Some("aside"), "p"),
    }
}

/// The inlines as the editor's HTML: the same elements the published page
/// draws, every text escaped.
pub(crate) fn inline_html(inlines: &[Inline]) -> String {
    fn escape(text: &str, html: &mut String) {
        for c in text.chars() {
            match c {
                '&' => html.push_str("&amp;"),
                '<' => html.push_str("&lt;"),
                '>' => html.push_str("&gt;"),
                '"' => html.push_str("&quot;"),
                _ => html.push(c),
            }
        }
    }
    fn write(inlines: &[Inline], html: &mut String) {
        for inline in inlines {
            match inline {
                Inline::Text { text } => escape(text, html),
                Inline::Code { text } => {
                    html.push_str("<code>");
                    escape(text, html);
                    html.push_str("</code>");
                }
                Inline::Strong { children } => {
                    html.push_str("<strong>");
                    write(children, html);
                    html.push_str("</strong>");
                }
                Inline::Emphasis { children } => {
                    html.push_str("<em>");
                    write(children, html);
                    html.push_str("</em>");
                }
                Inline::Link { href, children } => {
                    html.push_str("<a href=\"");
                    escape(href, html);
                    html.push_str("\">");
                    write(children, html);
                    html.push_str("</a>");
                }
            }
        }
    }
    let mut html = String::new();
    write(inlines, &mut html);
    html
}

#[cfg(test)]
mod tests {
    use sk_document::markdown::to_document;

    use super::*;

    fn text(text: &str) -> Inline {
        Inline::Text {
            text: text.to_owned(),
        }
    }

    fn strong(text: &str) -> Inline {
        Inline::Strong {
            children: vec![self::text(text)],
        }
    }

    /// Opening a document in the editor and saving it untouched gives it
    /// back as it was: an imported case study loses nothing.
    #[test]
    fn a_document_comes_back_as_it_went_in() {
        for markdown in [
            include_str!(
                "../../../../../../content-example/portfolio/case-studies/example-booking/fr.md"
            ),
            include_str!(
                "../../../../../../content-example/portfolio/case-studies/example-booking/en.md"
            ),
            include_str!("../../../../../../content-example/articles/bounded-contexts/fr.md"),
            "## Contexte\n\n1. un\n2. deux\n\n- trois\n\n> **Dit** [ici](https://example.com).\n\n## Code {.restricted}\n\n```rust\nfn main() {}\n```\n",
        ] {
            let document = to_document(markdown).expect("a document");
            let blocks = blocks_of(&document, &mut Ids::default());

            assert_eq!(document_of(&blocks).expect("still a document"), document);
        }
    }

    #[test]
    fn an_image_comes_back_with_its_words_trimmed() {
        let image: ImageName = "sunset-0123456789ab.jpg".parse().expect("an image's name");
        let document = Document::new(vec![Block::Image {
            image: image.clone(),
            alt: "A whiteboard".to_owned(),
            caption: Some("The first sketch".to_owned()),
            width: 1600,
            height: 900,
        }])
        .expect("a document");
        let mut blocks = blocks_of(&document, &mut Ids::default());
        assert_eq!(document_of(&blocks).expect("still a document"), document);

        let Content::Image(picture) = &mut blocks[0].content else {
            panic!("an image block");
        };

        picture.alt = "  A whiteboard ".to_owned();
        picture.caption = Some("   ".to_owned());
        assert_eq!(
            document_of(&blocks).expect("a document").blocks(),
            [Block::Image {
                image,
                alt: "A whiteboard".to_owned(),
                caption: None,
                width: 1600,
                height: 900,
            }]
        );
    }

    #[test]
    fn a_callout_is_written_a_paragraph_at_a_time() {
        let callout = |tone, words: &[&str]| Block::Callout {
            tone,
            paragraphs: words.iter().map(|words| vec![text(words)]).collect(),
        };
        let document = Document::new(vec![
            callout(Tone::Note, &["One.", "Two."]),
            callout(Tone::Exercise, &["Try it."]),
            Block::Formula {
                source: "x^2".to_owned(),
                caption: None,
            },
        ])
        .expect("a document");
        let blocks = blocks_of(&document, &mut Ids::default());

        assert_eq!(blocks.len(), 4);
        assert_eq!(document_of(&blocks).expect("still a document"), document);
    }

    #[test]
    fn empty_blocks_are_dropped_but_a_document_remains() {
        let mut ids = Ids::default();
        let blocks = vec![
            EditBlock::paragraph(ids.next()),
            EditBlock::text(ids.next(), TextKind::Quote, vec![text("")]),
        ];

        let document = document_of(&blocks).expect("a document");

        assert_eq!(
            document.blocks(),
            [Block::Paragraph {
                children: Vec::new()
            }]
        );
    }

    #[test]
    fn splitting_keeps_the_emphasis_on_both_sides() {
        let inlines = vec![text("A "), strong("bold"), text(" move")];

        let (before, after) = split(&inlines, 4);

        assert_eq!(before, [text("A "), strong("bo")]);
        assert_eq!(after, [strong("ld"), text(" move")]);
        assert_eq!(split(&inlines, 0), (Vec::new(), inlines.clone()));
        assert_eq!(split(&inlines, 11), (inlines.clone(), Vec::new()));
    }

    #[test]
    fn markdown_habits_change_the_block() {
        assert_eq!(
            shortcut("## Title"),
            Some((
                Shortcut::Text(TextKind::Heading {
                    level: 3,
                    visibility: Visibility::Public
                }),
                3
            ))
        );
        assert_eq!(
            shortcut("-\u{a0}item"),
            Some((Shortcut::Text(TextKind::Item { ordered: false }), 2))
        );
        assert_eq!(shortcut("```"), Some((Shortcut::Code, 3)));
        assert_eq!(shortcut("#hashtag"), None);
    }

    #[test]
    fn the_editor_s_html_escapes_what_it_shows() {
        let inlines = vec![
            text("1 < 2 & "),
            Inline::Link {
                href: "https://example.com/?a=\"b\"".to_owned(),
                children: vec![strong("<b>")],
            },
        ];

        assert_eq!(
            inline_html(&inlines),
            "1 &lt; 2 &amp; <a href=\"https://example.com/?a=&quot;b&quot;\"><strong>&lt;b&gt;</strong></a>"
        );
    }

    #[test]
    fn code_and_links_wrap_a_range() {
        let inlines = vec![text("call main now")];

        let coded = toggle_code(&inlines, 5, 9);
        assert_eq!(
            coded,
            [
                text("call "),
                Inline::Code {
                    text: "main".to_owned()
                },
                text(" now")
            ]
        );
        assert_eq!(toggle_code(&coded, 5, 9), inlines);

        let linked = link(&inlines, 0, 4, Some("/fr/method"));
        assert_eq!(link_at(&linked, 2).as_deref(), Some("/fr/method"));
        assert_eq!(link(&linked, 0, 4, None), inlines);
    }

    #[test]
    fn a_pasted_link_the_site_would_not_follow_keeps_its_text_only() {
        let pasted = vec![Inline::Link {
            href: "javascript:alert(1)".to_owned(),
            children: vec![text("click")],
        }];

        assert_eq!(safe_links(pasted), [text("click")]);
    }

    #[test]
    fn neighbours_of_one_kind_join() {
        assert_eq!(
            normalized(vec![
                text("a"),
                text("b"),
                strong(""),
                strong("c"),
                strong("d")
            ]),
            [text("ab"), strong("cd")]
        );
    }
}
