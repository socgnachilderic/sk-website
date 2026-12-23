//! What Ctrl+Z takes back, across blocks: the state of the blocks before
//! each change. A change of structure (a block cut, joined, turned, moved,
//! added or taken away) is one step; typing in one block is one step until
//! it pauses or moves to another block.

use super::model::EditBlock;

/// The blocks at one moment, and the block the change was made in: the
/// caret goes back there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Snapshot {
    pub(crate) blocks: Vec<EditBlock>,
    pub(crate) focus: Option<u32>,
}

/// The steps back and forth.
#[derive(Debug, Default)]
pub(crate) struct History {
    back: Vec<Snapshot>,
    forth: Vec<Snapshot>,
    /// The block being typed in, and when it last was (milliseconds).
    typing: Option<(u32, f64)>,
}

impl History {
    /// The most steps kept back.
    const LIMIT: usize = 200;
    /// A pause in typing longer than this starts another step.
    const PAUSE_MS: f64 = 1_000.0;

    /// Before a change of structure: `state` is what it leaves.
    pub(crate) fn before(&mut self, state: Snapshot) {
        self.typing = None;
        self.push(state);
    }

    /// Before typing in block `id` at `now`: a step only when a run of
    /// typing starts.
    pub(crate) fn before_typing(&mut self, state: Snapshot, id: u32, now: f64) {
        let going_on = self
            .typing
            .is_some_and(|(block, last)| block == id && now - last < Self::PAUSE_MS);

        if !going_on {
            self.push(state);
        }

        self.typing = Some((id, now));
    }

    /// The state to go back to from `now`, if any.
    pub(crate) fn undo(&mut self, now: Snapshot) -> Option<Snapshot> {
        let state = self.back.pop()?;
        self.forth.push(now);
        self.typing = None;
        Some(state)
    }

    /// The state undone last, to go to again from `now`, if any.
    pub(crate) fn redo(&mut self, now: Snapshot) -> Option<Snapshot> {
        let state = self.forth.pop()?;
        self.back.push(now);
        self.typing = None;
        Some(state)
    }

    fn push(&mut self, state: Snapshot) {
        if self.back.last() == Some(&state) {
            return;
        }

        self.back.push(state);

        if self.back.len() > Self::LIMIT {
            self.back.remove(0);
        }

        self.forth.clear();
    }
}

#[cfg(test)]
mod tests {
    use sk_document::Inline;

    use super::*;
    use crate::features::document::editor::model::TextKind;

    fn state(texts: &[&str]) -> Snapshot {
        Snapshot {
            blocks: texts
                .iter()
                .zip(1..)
                .map(|(text, id)| {
                    EditBlock::text(
                        id,
                        TextKind::Paragraph,
                        vec![Inline::Text {
                            text: (*text).to_owned(),
                        }],
                    )
                })
                .collect(),
            focus: Some(1),
        }
    }

    #[test]
    fn typing_without_a_pause_is_one_step_and_a_cut_another() {
        let mut history = History::default();
        history.before_typing(state(&["a"]), 1, 0.0);
        history.before_typing(state(&["ab"]), 1, 300.0);
        history.before_typing(state(&["abc"]), 1, 600.0);
        history.before(state(&["abcd"]));

        let now = state(&["abcd", ""]);
        assert_eq!(history.undo(now.clone()), Some(state(&["abcd"])));
        assert_eq!(history.undo(state(&["abcd"])), Some(state(&["a"])));
        assert_eq!(history.undo(state(&["a"])), None);
        assert_eq!(history.redo(state(&["a"])), Some(state(&["abcd"])));
        assert_eq!(history.redo(state(&["abcd"])), Some(now));
    }

    #[test]
    fn a_pause_or_another_block_starts_a_step_and_a_change_forgets_what_was_undone() {
        let mut history = History::default();
        history.before_typing(state(&["a", "x"]), 1, 0.0);
        history.before_typing(state(&["ab", "x"]), 1, 2_000.0);
        history.before_typing(state(&["abc", "x"]), 2, 2_100.0);

        assert_eq!(
            history.undo(state(&["abc", "xy"])),
            Some(state(&["abc", "x"]))
        );
        history.before(state(&["abc", "x"]));
        assert_eq!(history.redo(state(&["abc", "x", ""])), None);
        assert_eq!(
            history.undo(state(&["abc", "x", ""])),
            Some(state(&["abc", "x"]))
        );
        assert_eq!(
            history.undo(state(&["abc", "x"])),
            Some(state(&["ab", "x"]))
        );
        assert_eq!(history.undo(state(&["ab", "x"])), Some(state(&["a", "x"])));
    }
}
