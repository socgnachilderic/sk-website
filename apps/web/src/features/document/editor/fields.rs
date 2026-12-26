//! The blocks written in fields of their own: a blank one of each kind, and
//! what is kept of one once written.

use sk_document::{Block, Step};

use crate::i18n::{Locale, td_string};

/// A block written in fields, as the block menu offers it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FieldKind {
    Formula,
    Drawing,
    KeyFigure,
    Decision,
    BeforeAfter,
    Timeline,
    Technology,
}

impl FieldKind {
    pub(crate) const ALL: [Self; 7] = [
        Self::Formula,
        Self::Drawing,
        Self::KeyFigure,
        Self::Decision,
        Self::BeforeAfter,
        Self::Timeline,
        Self::Technology,
    ];

    pub(crate) fn label(self, locale: Locale) -> &'static str {
        match self {
            Self::Formula => td_string!(locale, editor.blocks.formula),
            Self::Drawing => td_string!(locale, editor.blocks.drawing),
            Self::KeyFigure => td_string!(locale, editor.blocks.key_figure),
            Self::Decision => td_string!(locale, editor.blocks.decision),
            Self::BeforeAfter => td_string!(locale, editor.blocks.before_after),
            Self::Timeline => td_string!(locale, editor.blocks.timeline),
            Self::Technology => td_string!(locale, editor.blocks.technology),
        }
    }

    /// Whether it starts from the text of the block it replaces.
    pub(crate) fn takes_text(self) -> bool {
        matches!(self, Self::Formula | Self::Drawing)
    }

    /// The block to fill, holding `text` when it takes some.
    pub(crate) fn blank(self, text: &str) -> Block {
        match self {
            Self::Formula => Block::Formula {
                source: text.to_owned(),
                caption: None,
            },
            Self::Drawing => Block::Drawing {
                source: text.to_owned(),
                alt: String::new(),
                caption: None,
            },
            Self::KeyFigure => Block::KeyFigure {
                value: String::new(),
                label: String::new(),
            },
            Self::Decision => Block::Decision {
                choice: String::new(),
                reason: String::new(),
                alternatives: None,
            },
            Self::BeforeAfter => Block::BeforeAfter {
                before: String::new(),
                after: String::new(),
            },
            Self::Timeline => Block::Timeline {
                steps: vec![Step::default()],
            },
            Self::Technology => Block::Technology {
                technology: String::new(),
                note: None,
            },
        }
    }
}

/// The source a formula or a figure is drawn from.
pub(crate) fn source_of(block: &Block) -> String {
    match block {
        Block::Formula { source, .. } | Block::Drawing { source, .. } => source.clone(),
        _ => String::new(),
    }
}

fn trimmed(text: &str) -> String {
    text.trim().to_owned()
}

fn some(text: Option<&String>) -> Option<String> {
    text.map(|text| trimmed(text))
        .filter(|text| !text.is_empty())
}

/// The block as the document keeps it: its words trimmed, its blank parts
/// left out; `None` when nothing was written in it.
pub(crate) fn tidy(block: &Block) -> Option<Block> {
    let block = match block {
        Block::Formula { source, caption } => Block::Formula {
            source: trimmed(source),
            caption: some(caption.as_ref()),
        },
        Block::Drawing {
            source,
            alt,
            caption,
        } => Block::Drawing {
            source: source.trim_end().to_owned(),
            alt: trimmed(alt),
            caption: some(caption.as_ref()),
        },
        Block::KeyFigure { value, label } => Block::KeyFigure {
            value: trimmed(value),
            label: trimmed(label),
        },
        Block::Decision {
            choice,
            reason,
            alternatives,
        } => Block::Decision {
            choice: trimmed(choice),
            reason: trimmed(reason),
            alternatives: some(alternatives.as_ref()),
        },
        Block::BeforeAfter { before, after } => Block::BeforeAfter {
            before: trimmed(before),
            after: trimmed(after),
        },
        Block::Timeline { steps } => Block::Timeline {
            steps: steps
                .iter()
                .map(|step| Step {
                    when: trimmed(&step.when),
                    what: trimmed(&step.what),
                })
                .filter(|step| *step != Step::default())
                .collect(),
        },
        Block::Technology { technology, note } => Block::Technology {
            technology: trimmed(technology),
            note: some(note.as_ref()),
        },
        other => other.clone(),
    };

    (!is_blank(&block)).then_some(block)
}

/// Whether nothing was written in the block.
pub(crate) fn is_blank(block: &Block) -> bool {
    let blank = |texts: &[&str]| texts.iter().all(|text| text.trim().is_empty());

    match block {
        // A caption alone draws nothing.
        Block::Formula { source, .. } | Block::Drawing { source, .. } => blank(&[source]),
        Block::KeyFigure { value, label } => blank(&[value, label]),
        Block::Decision {
            choice,
            reason,
            alternatives,
        } => blank(&[choice, reason, alternatives.as_deref().unwrap_or_default()]),
        Block::BeforeAfter { before, after } => blank(&[before, after]),
        Block::Timeline { steps } => steps.iter().all(|step| blank(&[&step.when, &step.what])),
        Block::Technology { technology, .. } => blank(&[technology]),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_left_blank_is_not_kept() {
        for kind in FieldKind::ALL {
            assert_eq!(tidy(&kind.blank("")), None, "{kind:?}");
        }
    }

    #[test]
    fn a_timeline_keeps_the_steps_written() {
        let step = |when: &str, what: &str| Step {
            when: when.to_owned(),
            what: what.to_owned(),
        };

        assert_eq!(
            tidy(&Block::Timeline {
                steps: vec![step(" 2024 ", "Start"), step("", "  ")],
            }),
            Some(Block::Timeline {
                steps: vec![step("2024", "Start")],
            })
        );
    }

    #[test]
    fn a_figure_starts_from_the_text_it_replaces() {
        assert_eq!(source_of(&FieldKind::Drawing.blank("#rect()")), "#rect()");
        assert!(!FieldKind::Decision.takes_text());
    }
}
