//! The state of one editor, shared by its parts through context: the blocks,
//! where the caret goes next, the menu and the link being written.

use leptos::prelude::*;
use sk_document::{Block, ContentKind, Document, DocumentError, Inline};
use sk_kernel::Visibility;

use super::fields::{FieldKind, source_of};
use super::history::{History, Snapshot};
use super::model::{
    Content, EditBlock, Ids, Picture, TextKind, blocks_of, document_of, split, text_len,
};
use super::upload::UploadFailure;

/// The time, in milliseconds: when typing pauses. Nothing is typed on the
/// server.
fn now_ms() -> f64 {
    #[cfg(feature = "hydrate")]
    {
        leptos::web_sys::js_sys::Date::now()
    }
    #[cfg(not(feature = "hydrate"))]
    {
        0.0
    }
}

/// Where the caret goes once the blocks are drawn: a block, and the
/// selection in it, in characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Caret {
    pub(crate) block: u32,
    pub(crate) start: usize,
    pub(crate) end: usize,
}

/// What a block may become, from the block menu or a shortcut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Turn {
    Text(TextKind),
    Code,
    /// A section title keeps its section from some readers.
    Kept(Visibility),
    /// An image the owner picks, in place of an empty block or after it.
    Image,
    /// A block with fields of its own, blank, in place of an empty block or
    /// after it; a formula or a figure starts from the block's text.
    Fields(FieldKind),
    Remove,
}

/// The block menu, open under a block: typed after `/`, or opened by
/// Ctrl+/ or the toolbar.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Menu {
    pub(crate) block: u32,
    /// What was typed after `/`; empty when opened otherwise.
    pub(crate) query: String,
    /// Whether the block holds `/` and the query, to clear when chosen.
    pub(crate) typed: bool,
    pub(crate) chosen: usize,
    /// Its distance from the top of the editor, in pixels.
    pub(crate) top: f64,
}

/// The link being written over a selection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Linking {
    pub(crate) block: u32,
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) href: String,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Editing {
    /// What the document is: where its images go.
    pub(crate) kind: ContentKind,
    pub(crate) blocks: RwSignal<Vec<EditBlock>>,
    ids: StoredValue<Ids>,
    pub(crate) caret: RwSignal<Option<Caret>>,
    /// Counts the changes, so the page knows when to save.
    pub(crate) edits: RwSignal<u32>,
    pub(crate) menu: RwSignal<Option<Menu>>,
    pub(crate) linking: RwSignal<Option<Linking>>,
    /// The block the caret was last in: where the toolbar acts.
    pub(crate) current: RwSignal<Option<u32>>,
    /// The drawings that come with the document, by name: their SVG.
    pub(crate) drawings: StoredValue<Vec<(String, String)>>,
    /// The hidden field the owner picks an image with.
    pub(crate) picker: NodeRef<leptos::html::Input>,
    /// Where the image being picked goes: the block it was asked from.
    pub(crate) picking: RwSignal<Option<u32>>,
    pub(crate) sending: RwSignal<Sending>,
    /// What Ctrl+Z takes back.
    history: StoredValue<History>,
}

/// Where an image on its way to the server stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Sending {
    #[default]
    Idle,
    Busy,
    Failed(UploadFailure),
}

impl Editing {
    pub(crate) fn new(
        kind: ContentKind,
        document: &Document,
        drawings: Vec<(String, String)>,
    ) -> Self {
        let mut ids = Ids::default();
        let blocks = blocks_of(document, &mut ids);
        Self {
            kind,
            blocks: RwSignal::new(blocks),
            ids: StoredValue::new(ids),
            caret: RwSignal::new(None),
            edits: RwSignal::new(0),
            menu: RwSignal::new(None),
            linking: RwSignal::new(None),
            current: RwSignal::new(None),
            drawings: StoredValue::new(drawings),
            picker: NodeRef::new(),
            picking: RwSignal::new(None),
            sending: RwSignal::new(Sending::Idle),
            history: StoredValue::new(History::default()),
        }
    }

    /// The document the blocks write.
    ///
    /// # Errors
    ///
    /// The rule of the document format the blocks break.
    pub(crate) fn document(&self) -> Result<Document, DocumentError> {
        self.blocks.with_untracked(|blocks| document_of(blocks))
    }

    pub(crate) fn drawing(&self, name: &str) -> Option<String> {
        self.drawings.with_value(|drawings| {
            drawings
                .iter()
                .find(|(known, _)| known == name)
                .map(|(_, svg)| svg.clone())
        })
    }

    fn next_id(&self) -> u32 {
        let mut id = 0;
        self.ids.update_value(|ids| id = ids.next());
        id
    }

    fn changed(&self) {
        self.edits.update(|edits| *edits += 1);
    }

    fn snapshot(&self, focus: Option<u32>) -> Snapshot {
        Snapshot {
            blocks: self.blocks.get_untracked(),
            focus,
        }
    }

    /// Before a change of structure made at block `focus`.
    fn checkpoint(&self, focus: u32) {
        let state = self.snapshot(Some(focus));
        self.history.update_value(|history| history.before(state));
    }

    /// Before typing in block `id`.
    fn typing(&self, id: u32) {
        let state = self.snapshot(Some(id));
        self.history
            .update_value(|history| history.before_typing(state, id, now_ms()));
    }

    /// Takes the last change back, whatever block it was made in.
    pub(crate) fn undo(&self) {
        let now = self.snapshot(self.current.get_untracked());
        let mut state = None;
        self.history
            .update_value(|history| state = history.undo(now));

        if let Some(state) = state {
            self.restore(state);
        }
    }

    /// Makes the change taken back last again.
    pub(crate) fn redo(&self) {
        let now = self.snapshot(self.current.get_untracked());
        let mut state = None;
        self.history
            .update_value(|history| state = history.redo(now));

        if let Some(state) = state {
            self.restore(state);
        }
    }

    /// Shows `state` again. Every block gets a new identifier, so each is
    /// drawn anew: the page's elements hold the text typed since.
    fn restore(&self, state: Snapshot) {
        let Snapshot { mut blocks, focus } = state;
        let mut caret = None;

        for block in &mut blocks {
            let id = self.next_id();

            if Some(block.id) == focus {
                caret = Some(Caret {
                    block: id,
                    start: usize::MAX,
                    end: usize::MAX,
                });
            }

            block.id = id;
        }

        let caret = caret.or_else(|| {
            blocks.first().map(|block| Caret {
                block: block.id,
                start: 0,
                end: 0,
            })
        });
        self.menu.set(None);
        self.blocks.set(blocks);
        self.caret.set(caret);
        self.changed();
    }

    pub(crate) fn index(&self, id: u32) -> Option<usize> {
        self.blocks
            .with_untracked(|blocks| blocks.iter().position(|block| block.id == id))
    }

    pub(crate) fn block(&self, id: u32) -> Option<EditBlock> {
        self.blocks
            .with_untracked(|blocks| blocks.iter().find(|block| block.id == id).cloned())
    }

    /// The block `offset` places away from `id`.
    pub(crate) fn neighbour(&self, id: u32, offset: isize) -> Option<EditBlock> {
        let index = self.index(id)?.checked_add_signed(offset)?;
        self.blocks
            .with_untracked(|blocks| blocks.get(index).cloned())
    }

    /// The number of a list item among the items before it.
    pub(crate) fn ordinal(&self, id: u32) -> usize {
        self.blocks.with(|blocks| {
            let Some(index) = blocks.iter().position(|block| block.id == id) else {
                return 1;
            };

            let kind = blocks[index].text_kind();
            1 + blocks[..index]
                .iter()
                .rev()
                .take_while(|block| block.text_kind() == kind)
                .count()
        })
    }

    pub(crate) fn place(&self, block: u32, start: usize, end: usize) {
        self.caret.set(Some(Caret { block, start, end }));
    }

    /// Keeps the text the page shows for block `id`.
    pub(crate) fn keep_inlines(&self, id: u32, inlines: Vec<Inline>) {
        self.typing(id);
        self.blocks.update(|blocks| {
            if let Some(EditBlock {
                content: Content::Text { inlines: kept, .. },
                ..
            }) = blocks.iter_mut().find(|block| block.id == id)
            {
                *kept = inlines;
            }
        });
        self.changed();
    }

    /// Keeps the source or the language of the code block `id`.
    pub(crate) fn keep_code(&self, id: u32, source: Option<String>, language: Option<String>) {
        self.typing(id);
        self.blocks.update(|blocks| {
            if let Some(EditBlock {
                content:
                    Content::Code {
                        source: kept_source,
                        language: kept_language,
                    },
                ..
            }) = blocks.iter_mut().find(|block| block.id == id)
            {
                if let Some(source) = source {
                    *kept_source = source;
                }

                if let Some(language) = language {
                    *kept_language = Some(language).filter(|language| !language.is_empty());
                }
            }
        });
        self.changed();
    }

    /// Keeps the text alternative or the caption of the image `id`.
    pub(crate) fn keep_picture(&self, id: u32, alt: Option<String>, caption: Option<String>) {
        self.typing(id);
        self.blocks.update(|blocks| {
            if let Some(EditBlock {
                content: Content::Image(picture),
                ..
            }) = blocks.iter_mut().find(|block| block.id == id)
            {
                if let Some(alt) = alt {
                    picture.alt = alt;
                }

                if let Some(caption) = caption {
                    picture.caption = Some(caption);
                }
            }
        });
        self.changed();
    }

    /// Keeps what `write` changes in the fields of block `id`.
    pub(crate) fn keep_fields(&self, id: u32, write: impl FnOnce(&mut Block)) {
        self.typing(id);
        self.blocks.update(|blocks| {
            if let Some(EditBlock {
                content: Content::Fields(block),
                ..
            }) = blocks.iter_mut().find(|block| block.id == id)
            {
                write(block);
            }
        });
        self.changed();
    }

    /// Changes which fields block `id` has: it is drawn anew.
    pub(crate) fn reshape(&self, id: u32, write: impl FnOnce(&mut Block)) {
        let Some(EditBlock {
            content: Content::Fields(mut block),
            ..
        }) = self.block(id)
        else {
            return;
        };

        write(&mut block);
        let new = self.next_id();
        self.replace(
            id,
            vec![EditBlock {
                id: new,
                content: Content::Fields(block),
            }],
            Some(Caret {
                block: new,
                start: usize::MAX,
                end: usize::MAX,
            }),
        );
    }

    /// Opens the file chooser for an image that goes at block `id`.
    pub(crate) fn pick_image(&self, id: u32) {
        self.picking.set(Some(id));

        if let Some(input) = self.picker.get_untracked() {
            crate::shared::files::pick(&input);
        }
    }

    /// Shows `picture` in place of block `at` when it is an empty
    /// paragraph, else after it; the focus goes to it, for its words.
    pub(crate) fn put_picture(&self, at: Option<u32>, picture: Picture) {
        let new = self.next_id();
        let image = EditBlock {
            id: new,
            content: Content::Image(picture),
        };
        let caret = Some(Caret {
            block: new,
            start: 0,
            end: 0,
        });
        let target = at
            .and_then(|id| self.block(id))
            .or_else(|| self.blocks.with_untracked(|blocks| blocks.last().cloned()));

        match target {
            Some(block)
                if block.text_kind() == Some(TextKind::Paragraph) && block.inlines().is_empty() =>
            {
                self.replace(block.id, vec![image], caret);
            }
            Some(block) => {
                let kept = block.clone();
                self.replace(block.id, vec![kept, image], caret);
            }
            None => {
                self.history.update_value(|history| {
                    history.before(Snapshot {
                        blocks: Vec::new(),
                        focus: None,
                    });
                });
                self.blocks.set(vec![image]);
                self.caret.set(caret);
                self.changed();
            }
        }
    }

    /// Puts `with` in place of block `id`, then the caret where `caret` says.
    fn replace(&self, id: u32, with: Vec<EditBlock>, caret: Option<Caret>) {
        self.checkpoint(id);
        self.blocks.update(|blocks| {
            if let Some(index) = blocks.iter().position(|block| block.id == id) {
                blocks.splice(index..=index, with);
            }

            if blocks.is_empty() {
                blocks.push(EditBlock::paragraph(0));
            }
        });
        self.caret.set(caret);
        self.changed();
    }

    /// Cuts block `id` at the selection: what comes before stays (its page
    /// element already shows it), what comes after starts a new block.
    pub(crate) fn split(&self, id: u32, inlines: &[Inline], start: usize, end: usize) {
        let Some(kind) = self.block(id).and_then(|block| block.text_kind()) else {
            return;
        };

        let (before, _) = split(inlines, start);
        let (_, after) = split(inlines, end);

        // Enter on an empty item leaves the list, and so for a callout.
        if matches!(kind, TextKind::Item { .. } | TextKind::Callout(_))
            && before.is_empty()
            && after.is_empty()
        {
            self.turn(id, Turn::Text(TextKind::Paragraph), &[]);
            return;
        }

        let next_kind = match kind {
            TextKind::Item { .. } | TextKind::Callout(_) => kind,
            _ => TextKind::Paragraph,
        };

        let new = self.next_id();
        let kept = EditBlock {
            id,
            content: Content::Text {
                kind,
                inlines: before,
            },
        };
        self.replace(
            id,
            vec![kept, EditBlock::text(new, next_kind, after)],
            Some(Caret {
                block: new,
                start: 0,
                end: 0,
            }),
        );
    }

    /// Joins block `id` to the block of text before it, keeping that one;
    /// answers the text the kept block now shows, for its page element.
    pub(crate) fn join_previous(&self, id: u32, inlines: &[Inline]) -> Option<(u32, Vec<Inline>)> {
        let previous = self.neighbour(id, -1)?;

        let Content::Text {
            kind,
            inlines: before,
        } = previous.content
        else {
            // A code block or a drawing before: the caret goes to it.
            self.place(previous.id, usize::MAX, usize::MAX);
            return None;
        };

        let at = text_len(&before);
        let mut joined = before;
        joined.extend_from_slice(inlines);
        let joined = super::model::normalized(joined);
        self.checkpoint(id);
        self.blocks.update(|blocks| {
            blocks.retain(|block| block.id != id);

            if let Some(block) = blocks.iter_mut().find(|block| block.id == previous.id) {
                block.content = Content::Text {
                    kind,
                    inlines: joined.clone(),
                };
            }
        });
        self.place(previous.id, at, at);
        self.changed();
        Some((previous.id, joined))
    }

    /// Turns block `id`, holding `inlines`, into another kind: drawn anew.
    pub(crate) fn turn(&self, id: u32, turn: Turn, inlines: &[Inline]) {
        let Some(block) = self.block(id) else {
            return;
        };

        let text = Inline::plain(inlines);
        let new = self.next_id();

        let (with, caret) = match turn {
            // An image comes from the file chooser, not from a block.
            Turn::Image => return,
            Turn::Remove => {
                let target = self
                    .neighbour(id, -1)
                    .or_else(|| self.neighbour(id, 1))
                    .map(|block| block.id);
                let caret = target.map(|block| Caret {
                    block,
                    start: usize::MAX,
                    end: usize::MAX,
                });
                (Vec::new(), caret)
            }
            Turn::Code => (
                vec![EditBlock {
                    id: new,
                    content: Content::Code {
                        language: None,
                        source: text,
                    },
                }],
                Some(Caret {
                    block: new,
                    start: usize::MAX,
                    end: usize::MAX,
                }),
            ),
            Turn::Fields(kind) => {
                let fresh = EditBlock {
                    id: new,
                    content: Content::Fields(kind.blank(&text)),
                };

                // Text a field cannot take stays, the new block after it.
                let with = if inlines.is_empty() || kind.takes_text() {
                    vec![fresh]
                } else {
                    vec![block, fresh]
                };

                (
                    with,
                    Some(Caret {
                        block: new,
                        start: usize::MAX,
                        end: usize::MAX,
                    }),
                )
            }
            Turn::Text(kind) => {
                let at = text_len(inlines);

                let inlines = match (&block.content, kind) {
                    // A title holds plain text.
                    (_, TextKind::Heading { .. }) => {
                        super::model::normalized(vec![Inline::Text { text }])
                    }
                    (Content::Code { source, .. }, _) => {
                        super::model::normalized(vec![Inline::Text {
                            text: source.clone(),
                        }])
                    }
                    (Content::Fields(block), _) => super::model::normalized(vec![Inline::Text {
                        text: source_of(block),
                    }]),
                    _ => inlines.to_vec(),
                };

                (
                    vec![EditBlock::text(new, kind, inlines)],
                    Some(Caret {
                        block: new,
                        start: at,
                        end: at,
                    }),
                )
            }
            Turn::Kept(visibility) => {
                let Some(TextKind::Heading { level: 2, .. }) = block.text_kind() else {
                    return;
                };

                let at = text_len(inlines);
                (
                    vec![EditBlock::text(
                        new,
                        TextKind::Heading {
                            level: 2,
                            visibility,
                        },
                        inlines.to_vec(),
                    )],
                    Some(Caret {
                        block: new,
                        start: at,
                        end: at,
                    }),
                )
            }
        };

        self.replace(id, with, caret);
    }

    /// A new paragraph after block `id`, holding `inlines`, the caret at
    /// its start.
    pub(crate) fn add_after(&self, id: u32, inlines: Vec<Inline>) {
        self.checkpoint(id);
        let new = self.next_id();
        self.blocks.update(|blocks| {
            let index = blocks
                .iter()
                .position(|block| block.id == id)
                .map_or(blocks.len(), |index| index + 1);
            blocks.insert(index, EditBlock::text(new, TextKind::Paragraph, inlines));
        });
        self.place(new, 0, 0);
        self.changed();
    }

    /// Moves block `id` one place up (`-1`) or down (`1`).
    pub(crate) fn shift(&self, id: u32, by: isize) {
        let Some(index) = self.index(id) else {
            return;
        };

        let Some(target) = index.checked_add_signed(by) else {
            return;
        };

        if target >= self.blocks.with_untracked(Vec::len) {
            return;
        }

        self.checkpoint(id);
        let moved = self.blocks.try_update(|blocks| {
            if target < blocks.len() {
                blocks.swap(index, target);
                true
            } else {
                false
            }
        });

        if moved == Some(true) {
            self.changed();
        }
    }

    /// The last block, or a new empty paragraph after it when it is not one:
    /// where a click below the blocks writes.
    pub(crate) fn tail(&self) -> u32 {
        let last = self.blocks.with_untracked(|blocks| blocks.last().cloned());

        match last {
            Some(block)
                if block.text_kind() == Some(TextKind::Paragraph) && block.inlines().is_empty() =>
            {
                self.place(block.id, 0, 0);
                block.id
            }
            Some(block) => {
                self.add_after(block.id, Vec::new());
                self.caret
                    .get_untracked()
                    .map_or(block.id, |caret| caret.block)
            }
            None => 0,
        }
    }
}
