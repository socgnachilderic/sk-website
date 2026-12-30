use std::collections::VecDeque;

use leptos::leptos_dom::helpers::IntervalHandle;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_i18n::I18nContext;

use super::drag::Drag;
use crate::features::clients::{
    Arrow, BoardEntry, BoardView, Column, TaskView, change_board, fetch_board,
};
use crate::i18n::{Locale, td_string, use_i18n};
use crate::shared::components::Toaster;
use crate::shared::error::AppError;
use crate::shared::hydration::use_hydrated;

/// What the task form holds: a task, and the column it is in or goes to.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Draft {
    pub(super) task: TaskView,
    pub(super) column: Column,
}

impl Draft {
    /// Whether the task is not on the board yet.
    pub(super) fn is_new(&self) -> bool {
        self.task.id.is_empty()
    }
}

/// The board on screen. A move shows at once and is sent after, one at a
/// time and in order; the server's answer is taken once none is left.
#[derive(Clone, Copy)]
pub(super) struct BoardDesk {
    project: StoredValue<String>,
    pub(super) board: RwSignal<BoardView>,
    /// The moves still to be sent.
    waiting: StoredValue<VecDeque<BoardEntry>>,
    sending: StoredValue<bool>,
    pub(super) drag: RwSignal<Option<Drag>>,
    /// What scrolls the lanes while a task is held near an edge.
    pub(super) scrolling: StoredValue<Option<IntervalHandle>>,
    /// What is read out after a move.
    pub(super) said: RwSignal<String>,
    /// The task whose handle takes the focus back: its card is drawn anew
    /// where it lands.
    focus: RwSignal<Option<String>>,
    pub(super) writing: RwSignal<bool>,
    pub(super) draft: RwSignal<Draft>,
    /// Whether the page is live. Known here, not by each card: one drawn
    /// where a task lands must take the focus at once.
    pub(super) hydrated: Signal<bool>,
    toaster: Toaster,
    i18n: I18nContext<Locale>,
}

impl BoardDesk {
    pub(super) fn new(project: String, board: BoardView) -> Self {
        let desk = Self {
            project: StoredValue::new(project),
            board: RwSignal::new(board),
            waiting: StoredValue::new(VecDeque::new()),
            sending: StoredValue::new(false),
            drag: RwSignal::new(None),
            scrolling: StoredValue::new(None),
            said: RwSignal::new(String::new()),
            focus: RwSignal::new(None),
            writing: RwSignal::new(false),
            draft: RwSignal::new(Draft::default()),
            hydrated: use_hydrated().into(),
            toaster: Toaster::use_toaster(),
            i18n: use_i18n(),
        };
        Effect::new(move |_| {
            if let Some(task) = desk.focus.get() {
                super::drag::focus_handle(&task);
            }
        });
        on_cleanup(move || super::drag::stop_scrolling(desk));
        desk
    }

    /// Whether the dragged task would land after every other of `column`.
    pub(super) fn drops_last(self, column: Column) -> bool {
        self.drag.with(|drag| {
            drag.as_ref().is_some_and(|drag| {
                drag.over.is_some_and(|(over, place)| {
                    let others = self.board.with(|board| {
                        board
                            .tasks(column)
                            .iter()
                            .filter(|task| task.id != drag.task)
                            .count()
                    });
                    over == column && place >= others
                })
            })
        })
    }

    /// Whether the dragged task would land right before this one.
    pub(super) fn drops_before(self, task: &str) -> bool {
        self.drag.with(|drag| {
            drag.as_ref().is_some_and(|drag| {
                drag.task != task
                    && drag.over.is_some()
                    && drag.over
                        == self
                            .board
                            .with(|board| board.place_without(task, &drag.task))
            })
        })
    }

    pub(super) fn move_to(self, task: String, column: Column, place: usize) {
        let moved = self
            .board
            .try_update(|board| board.move_to(&task, column, place))
            .unwrap_or_default();

        if !moved {
            return;
        }

        self.say_place(&task);
        self.waiting.update_value(|waiting| {
            waiting.push_back(BoardEntry::Move {
                task,
                column,
                place,
            });
        });
        self.send_waiting();
    }

    /// Moves a task by the keyboard, and keeps the focus on it.
    pub(super) fn step(self, task: String, arrow: Arrow) {
        let to = self
            .board
            .with_untracked(|board| board.beside(&task, arrow));

        if let Some((column, place)) = to {
            self.move_to(task.clone(), column, place);
            self.focus.set(Some(task));
        }
    }

    fn say_place(self, task: &str) {
        let locale = self.i18n.get_locale_untracked();
        let said = self.board.with_untracked(|board| {
            let (column, place) = board.find(task)?;
            let tasks = board.tasks(column);
            Some(
                td_string!(
                    locale,
                    board.moved,
                    title = tasks[place].title.clone(),
                    column = column.label(locale),
                    place = place + 1,
                    count = tasks.len()
                )
                .to_string(),
            )
        });
        self.said.set(said.unwrap_or_default());
    }

    fn send_waiting(self) {
        if self.sending.get_value() {
            return;
        }

        self.sending.set_value(true);
        spawn_local(async move {
            // The page may be left before the last move is sent: what was
            // taken in hand is sent all the same.
            while let Some(entry) = self.waiting.try_update_value(VecDeque::pop_front).flatten() {
                let Some(project) = self.project.try_get_value() else {
                    return;
                };

                match change_board(project.clone(), entry).await {
                    Ok(board) => self.take(board),
                    Err(error) => {
                        // What the screen shows is not what is kept: the
                        // moves that follow no longer make sense.
                        self.waiting.try_update_value(VecDeque::clear);
                        self.toaster
                            .fail(error.message(self.i18n.get_locale_untracked()));

                        if let Ok(board) = fetch_board(project).await {
                            self.board.try_set(board);
                        }
                    }
                }
            }

            self.sending.try_update_value(|sending| *sending = false);
        });
    }

    /// Shows the server's board, unless moves are still to be sent or a
    /// newer one came first.
    fn take(self, board: BoardView) {
        let waiting = self
            .waiting
            .try_with_value(|waiting| !waiting.is_empty())
            .unwrap_or(true);

        if waiting {
            return;
        }

        self.board.try_maybe_update(|shown| {
            let newer = board.revision > shown.revision;

            if newer {
                // Cards are drawn anew only when something changed.
                *shown = board;
            }

            (newer, ())
        });
    }

    pub(super) fn write_new(self, column: Column) {
        self.draft.set(Draft {
            task: TaskView::default(),
            column,
        });
        self.writing.set(true);
    }

    pub(super) fn write(self, task: TaskView) {
        let column = self
            .board
            .with_untracked(|board| board.find(&task.id))
            .map_or_else(Column::default, |(column, _)| column);
        self.draft.set(Draft { task, column });
        self.writing.set(true);
    }

    /// Keeps what the form says.
    pub(super) async fn keep(self, draft: Draft) -> Result<(), AppError> {
        let project = self.project.get_value();

        if draft.is_new() {
            let entry = BoardEntry::Add {
                title: draft.task.title,
                note: draft.task.note,
                column: draft.column,
            };
            self.take(change_board(project, entry).await?);
            return Ok(());
        }

        let task = draft.task.id.clone();
        self.take(change_board(project, BoardEntry::Rewrite(draft.task)).await?);
        let elsewhere = self
            .board
            .try_with_untracked(|board| board.find(&task))
            .flatten()
            .is_some_and(|(column, _)| column != draft.column);

        if elsewhere {
            let last = self
                .board
                .with_untracked(|board| board.tasks(draft.column).len());
            self.move_to(task, draft.column, last);
        }

        Ok(())
    }

    pub(super) async fn remove(self, task: String) -> Result<(), AppError> {
        let project = self.project.get_value();
        self.take(change_board(project, BoardEntry::Remove { task }).await?);
        Ok(())
    }
}
