use crate::{Block, Document, Inline, Step};

/// What stands in place of hidden words.
const HIDDEN: &str = "•••";

/// Words kept out of what readers get, whatever their case: a client's
/// name, a figure.
#[derive(Debug, Clone, Default)]
pub struct Mask {
    /// Each word as its characters, in lower case; the longest first, so
    /// that `Acme Corp` goes before `Acme`.
    words: Vec<Vec<String>>,
}

/// A character compared without its case; every blank is the same.
fn folded(character: char) -> String {
    if character.is_whitespace() {
        " ".to_owned()
    } else {
        character.to_lowercase().collect()
    }
}

impl Mask {
    pub fn new<'a>(words: impl IntoIterator<Item = &'a str>) -> Self {
        let mut words: Vec<Vec<String>> = words
            .into_iter()
            .map(|word| word.trim().chars().map(folded).collect())
            .filter(|word: &Vec<String>| !word.is_empty())
            .collect();
        words.sort_by_key(|word| std::cmp::Reverse(word.len()));
        Self { words }
    }

    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }

    /// `text` with its hidden words replaced. Only whole words are: hiding
    /// `art` leaves `part` alone.
    #[must_use]
    pub fn text(&self, text: &str) -> String {
        if self.is_empty() {
            return text.to_owned();
        }

        let characters: Vec<char> = text.chars().collect();
        let compared: Vec<String> = characters.iter().copied().map(folded).collect();
        let mut shown = String::with_capacity(text.len());
        let mut at = 0;

        while at < characters.len() {
            let hidden = self.words.iter().find(|word| {
                compared[at..].starts_with(word) && stands_alone(&characters, at, word.len())
            });

            if let Some(word) = hidden {
                shown.push_str(HIDDEN);
                at += word.len();
            } else {
                shown.push(characters[at]);
                at += 1;
            }
        }

        shown
    }

    /// Whether `text` holds a hidden word, even within another or without
    /// its blanks: for addresses and names of files, which are not prose.
    pub fn hides(&self, text: &str) -> bool {
        let bare = |characters: &mut dyn Iterator<Item = char>| -> String {
            characters
                .filter(|character| character.is_alphanumeric())
                .flat_map(char::to_lowercase)
                .collect()
        };
        let text = bare(&mut text.chars());
        self.words.iter().any(|word| {
            let word = bare(&mut word.iter().flat_map(|part| part.chars()));
            !word.is_empty() && text.contains(&word)
        })
    }

    fn optional(&self, text: Option<&String>) -> Option<String> {
        text.map(|text| self.text(text))
    }

    fn inlines(&self, inlines: &[Inline]) -> Vec<Inline> {
        inlines
            .iter()
            .flat_map(|inline| match inline {
                Inline::Text { text } => vec![Inline::Text {
                    text: self.text(text),
                }],
                Inline::Code { text } => vec![Inline::Code {
                    text: self.text(text),
                }],
                Inline::Strong { children } => vec![Inline::Strong {
                    children: self.inlines(children),
                }],
                Inline::Emphasis { children } => vec![Inline::Emphasis {
                    children: self.inlines(children),
                }],
                // An address tells the name too: its text stays alone.
                Inline::Link { href, children } if self.hides(href) => self.inlines(children),
                Inline::Link { href, children } => vec![Inline::Link {
                    href: href.clone(),
                    children: self.inlines(children),
                }],
            })
            .collect()
    }

    fn lines(&self, lines: &[Vec<Inline>]) -> Vec<Vec<Inline>> {
        lines.iter().map(|line| self.inlines(line)).collect()
    }

    /// The block with its hidden words replaced; `None` when it cannot be
    /// shown without them.
    fn block(&self, block: &Block) -> Option<Block> {
        Some(match block {
            Block::Heading {
                level,
                text,
                visibility,
            } => Block::Heading {
                level: *level,
                text: self.text(text),
                visibility: *visibility,
            },
            Block::Paragraph { children } => Block::Paragraph {
                children: self.inlines(children),
            },
            Block::Quote { children } => Block::Quote {
                children: self.inlines(children),
            },
            Block::List { ordered, items } => Block::List {
                ordered: *ordered,
                items: self.lines(items),
            },
            Block::Callout { tone, paragraphs } => Block::Callout {
                tone: *tone,
                paragraphs: self.lines(paragraphs),
            },
            Block::Code { language, source } => Block::Code {
                language: language.clone(),
                source: self.text(source),
            },
            Block::Figure {
                diagram,
                alt,
                caption,
            } => Block::Figure {
                diagram: diagram.clone(),
                alt: self.text(alt),
                caption: self.optional(caption.as_ref()),
            },
            Block::Image { image, .. } if self.hides(&image.to_string()) => return None,
            Block::Image {
                image,
                alt,
                caption,
                width,
                height,
            } => Block::Image {
                image: image.clone(),
                alt: self.text(alt),
                caption: self.optional(caption.as_ref()),
                width: *width,
                height: *height,
            },
            // Replaced in their source, they might no longer draw.
            Block::Formula { source, .. } | Block::Drawing { source, .. } if self.hides(source) => {
                return None;
            }
            Block::Formula { source, caption } => Block::Formula {
                source: source.clone(),
                caption: self.optional(caption.as_ref()),
            },
            Block::Drawing {
                source,
                alt,
                caption,
            } => Block::Drawing {
                source: source.clone(),
                alt: self.text(alt),
                caption: self.optional(caption.as_ref()),
            },
            Block::KeyFigure { value, label } => Block::KeyFigure {
                value: self.text(value),
                label: self.text(label),
            },
            Block::Decision {
                choice,
                reason,
                alternatives,
            } => Block::Decision {
                choice: self.text(choice),
                reason: self.text(reason),
                alternatives: self.optional(alternatives.as_ref()),
            },
            Block::BeforeAfter { before, after } => Block::BeforeAfter {
                before: self.text(before),
                after: self.text(after),
            },
            Block::Timeline { steps } => Block::Timeline {
                steps: steps
                    .iter()
                    .map(|step| Step {
                        when: self.text(&step.when),
                        what: self.text(&step.what),
                    })
                    .collect(),
            },
            Block::Technology { technology, note } => Block::Technology {
                technology: technology.clone(),
                note: self.optional(note.as_ref()),
            },
        })
    }

    /// The document without the hidden words.
    #[must_use]
    pub fn document(&self, document: &Document) -> Document {
        if self.is_empty() {
            return document.clone();
        }

        document.with_blocks(
            document
                .blocks()
                .iter()
                .filter_map(|block| self.block(block))
                .collect(),
        )
    }
}

/// Whether the `length` characters from `at` are not part of a longer word.
fn stands_alone(characters: &[char], at: usize, length: usize) -> bool {
    let joined = |left: Option<&char>, right: Option<&char>| {
        left.is_some_and(|character| character.is_alphanumeric())
            && right.is_some_and(|character| character.is_alphanumeric())
    };
    let before = at.checked_sub(1).and_then(|before| characters.get(before));
    let end = at + length;
    !joined(before, characters.get(at)) && !joined(characters.get(end - 1), characters.get(end))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mask() -> Mask {
        Mask::new(["Acme", "Acme Corp", "Élan", "40 %"])
    }

    #[test]
    fn whole_words_are_hidden_whatever_their_case() {
        let mask = mask();

        for (written, shown) in [
            ("ACME sells stock.", "••• sells stock."),
            ("For Acme\u{a0}Corp, then acme's.", "For •••, then •••'s."),
            ("L'élan de l'équipe", "L'••• de l'équipe"),
            ("Down by 40 %.", "Down by •••."),
            ("The acmeist poets", "The acmeist poets"),
            ("", ""),
        ] {
            assert_eq!(mask.text(written), shown);
        }

        assert_eq!(Mask::default().text("Acme"), "Acme");
    }

    #[test]
    fn an_address_or_a_file_tells_a_name_in_one_word() {
        let mask = Mask::new(["Acme Corp"]);

        assert!(mask.hides("https://www.acmecorp.com/stock"));
        assert!(mask.hides("acme-corp-login-0123456789ab.png"));
        assert!(!mask.hides("https://example.com"));
    }

    #[test]
    fn nothing_of_a_document_tells_a_hidden_word() {
        let text = |text: &str| Inline::Text {
            text: text.to_owned(),
        };
        let document = Document::new(vec![
            Block::Heading {
                level: 2,
                text: "Why Acme".to_owned(),
                visibility: sk_kernel::Visibility::Public,
            },
            Block::List {
                ordered: false,
                items: vec![vec![Inline::Link {
                    href: "https://acme.example".to_owned(),
                    children: vec![Inline::Strong {
                        children: vec![text("Acme's shop")],
                    }],
                }]],
            },
            Block::Code {
                language: None,
                source: "struct Acme;".to_owned(),
            },
            Block::Drawing {
                source: "#text[Acme]".to_owned(),
                alt: "A plan".to_owned(),
                caption: None,
            },
            Block::Decision {
                choice: "Rust".to_owned(),
                reason: "ACME's servers are small".to_owned(),
                alternatives: Some("Acme's own".to_owned()),
            },
            Block::Timeline {
                steps: vec![Step {
                    when: "2025".to_owned(),
                    what: "Acme opens".to_owned(),
                }],
            },
        ])
        .expect("a document");

        let shown = mask().document(&document);

        let written = serde_json::to_string(&shown).expect("serialised");
        assert!(!written.to_lowercase().contains("acme"), "{written}");
        assert_eq!(shown.blocks().len(), 5, "the drawing is left out");
        assert!(written.contains("•••'s shop"));
    }
}
