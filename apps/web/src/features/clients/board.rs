use serde::{Deserialize, Serialize};

use crate::i18n::{Locale, td_string};

/// How far a task has come.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Column {
    #[default]
    Todo,
    Doing,
    Checking,
    Done,
}

impl Column {
    pub(crate) const ALL: [Self; 4] = [Self::Todo, Self::Doing, Self::Checking, Self::Done];

    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::Todo => "todo",
            Self::Doing => "doing",
            Self::Checking => "checking",
            Self::Done => "done",
        }
    }

    pub(crate) fn named(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|column| column.code() == code)
    }

    pub(crate) fn label(self, locale: Locale) -> &'static str {
        match self {
            Self::Todo => td_string!(locale, board.columns.todo),
            Self::Doing => td_string!(locale, board.columns.doing),
            Self::Checking => td_string!(locale, board.columns.checking),
            Self::Done => td_string!(locale, board.columns.done),
        }
    }

    /// The column on the right, or on the left.
    pub(crate) fn beside(self, right: bool) -> Option<Self> {
        let at = self as usize;
        let at = if right { at + 1 } else { at.checked_sub(1)? };
        Self::ALL.get(at).copied()
    }
}

/// Something to do for a project.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub(crate) struct TaskView {
    pub(crate) id: String,
    pub(crate) title: String,
    /// Blank when the title says it all.
    pub(crate) note: String,
}

/// The tasks of a project, in the order of [`Column::ALL`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct BoardView {
    /// How many changes it went through: an older answer never takes the
    /// place of a newer one.
    pub(crate) revision: i32,
    pub(crate) columns: [Vec<TaskView>; 4],
}

impl BoardView {
    pub(crate) fn tasks(&self, column: Column) -> &[TaskView] {
        &self.columns[column as usize]
    }

    /// Where a task is.
    pub(crate) fn find(&self, task: &str) -> Option<(Column, usize)> {
        Column::ALL.into_iter().find_map(|column| {
            let place = self
                .tasks(column)
                .iter()
                .position(|known| known.id == task)?;
            Some((column, place))
        })
    }

    /// The place of a task among the others, once `lifted` is taken out.
    pub(crate) fn place_without(&self, task: &str, lifted: &str) -> Option<(Column, usize)> {
        let (column, place) = self.find(task)?;
        let before = self.tasks(column)[..place]
            .iter()
            .filter(|known| known.id != lifted)
            .count();
        Some((column, before))
    }

    /// Puts a task at `place` among the others of `column`. Answers whether
    /// anything moved.
    pub(crate) fn move_to(&mut self, task: &str, column: Column, place: usize) -> bool {
        let Some(from) = self.find(task) else {
            return false;
        };

        let task = self.columns[from.0 as usize].remove(from.1);
        let tasks = &mut self.columns[column as usize];
        let place = place.min(tasks.len());
        tasks.insert(place, task);
        from != (column, place)
    }

    /// Where the arrow keys lead a task: `(column, place)`, none past an
    /// edge.
    pub(crate) fn beside(&self, task: &str, arrow: Arrow) -> Option<(Column, usize)> {
        let (column, place) = self.find(task)?;

        match arrow {
            Arrow::Up => Some((column, place.checked_sub(1)?)),
            Arrow::Down => (place + 1 < self.tasks(column).len()).then_some((column, place + 1)),
            Arrow::Left | Arrow::Right => {
                let column = column.beside(arrow == Arrow::Right)?;
                Some((column, place.min(self.tasks(column).len())))
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Arrow {
    Up,
    Down,
    Left,
    Right,
}

impl Arrow {
    pub(crate) fn of(key: &str) -> Option<Self> {
        match key {
            "ArrowUp" => Some(Self::Up),
            "ArrowDown" => Some(Self::Down),
            "ArrowLeft" => Some(Self::Left),
            "ArrowRight" => Some(Self::Right),
            _ => None,
        }
    }
}

/// A change of the board, as the page asks for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum BoardEntry {
    Add {
        title: String,
        note: String,
        column: Column,
    },
    Rewrite(TaskView),
    Move {
        task: String,
        column: Column,
        place: usize,
    },
    Remove {
        task: String,
    },
}

#[cfg(feature = "ssr")]
mod from_the_context {
    use client_application::{BoardChange, BoardDto};

    use super::{BoardEntry, BoardView, Column, TaskView};

    impl From<Column> for client_domain::Column {
        fn from(column: Column) -> Self {
            match column {
                Column::Todo => Self::Todo,
                Column::Doing => Self::Doing,
                Column::Checking => Self::Checking,
                Column::Done => Self::Done,
            }
        }
    }

    impl From<BoardEntry> for BoardChange {
        fn from(entry: BoardEntry) -> Self {
            match entry {
                BoardEntry::Add {
                    title,
                    note,
                    column,
                } => Self::Add {
                    title,
                    note: Some(note),
                    column: column.into(),
                },
                BoardEntry::Rewrite(task) => Self::Rewrite {
                    task: task.id,
                    title: task.title,
                    note: Some(task.note),
                },
                BoardEntry::Move {
                    task,
                    column,
                    place,
                } => Self::Move {
                    task,
                    column: column.into(),
                    place,
                },
                BoardEntry::Remove { task } => Self::Remove { task },
            }
        }
    }

    impl From<BoardDto> for BoardView {
        fn from(board: BoardDto) -> Self {
            Self {
                revision: board.revision,
                columns: board.columns.map(|tasks| {
                    tasks
                        .into_iter()
                        .map(|task| TaskView {
                            id: task.id,
                            title: task.title,
                            note: task.note.unwrap_or_default(),
                        })
                        .collect()
                }),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn board(columns: [&[&str]; 4]) -> BoardView {
        BoardView {
            revision: 0,
            columns: columns.map(|tasks| {
                tasks
                    .iter()
                    .map(|id| TaskView {
                        id: (*id).to_owned(),
                        ..TaskView::default()
                    })
                    .collect()
            }),
        }
    }

    #[test]
    fn a_task_dropped_where_it_was_has_not_moved() {
        let mut tasks = board([&["a", "b"], &[], &[], &[]]);

        assert!(!tasks.move_to("a", Column::Todo, 0));
        assert!(!tasks.move_to("absent", Column::Todo, 0));
        assert!(tasks.move_to("a", Column::Todo, 9));
        assert_eq!(tasks, board([&["b", "a"], &[], &[], &[]]));
    }

    #[test]
    fn the_arrows_stop_at_the_edges() {
        let tasks = board([&["a", "b", "c"], &["x"], &[], &["z"]]);

        assert_eq!(tasks.beside("a", Arrow::Up), None);
        assert_eq!(tasks.beside("a", Arrow::Left), None);
        assert_eq!(tasks.beside("z", Arrow::Right), None);
        assert_eq!(tasks.beside("c", Arrow::Down), None);
        assert_eq!(tasks.beside("a", Arrow::Down), Some((Column::Todo, 1)));
        assert_eq!(tasks.beside("c", Arrow::Right), Some((Column::Doing, 1)));
    }

    #[test]
    fn places_are_counted_among_the_others() {
        let tasks = board([&["a", "b", "c"], &[], &[], &[]]);

        assert_eq!(tasks.place_without("c", "a"), Some((Column::Todo, 1)));
        assert_eq!(tasks.place_without("a", "c"), Some((Column::Todo, 0)));
    }
}
