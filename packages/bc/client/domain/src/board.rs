//! The owner's board for a project: its tasks, in columns, in the order
//! they are to be done. It is the owner's own tool: the client never sees
//! it.

use std::fmt;
use std::str::FromStr;

use uuid::Uuid;

use crate::error::{line, words};
use crate::{ProjectId, ValidationError};

/// How far a task has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Column {
    Todo,
    Doing,
    /// Done, and to be checked.
    Checking,
    Done,
}

impl Column {
    pub const ALL: [Self; 4] = [Self::Todo, Self::Doing, Self::Checking, Self::Done];

    pub fn code(self) -> &'static str {
        match self {
            Self::Todo => "todo",
            Self::Doing => "doing",
            Self::Checking => "checking",
            Self::Done => "done",
        }
    }
}

/// The code of no column.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not a column")]
pub struct UnknownColumn(String);

impl FromStr for Column {
    type Err = UnknownColumn;

    fn from_str(code: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|column| column.code() == code)
            .ok_or_else(|| UnknownColumn(code.to_owned()))
    }
}

/// Names a task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TaskId(Uuid);

impl TaskId {
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn from_uuid(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(self) -> Uuid {
        self.0
    }
}

impl fmt::Display for TaskId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for TaskId {
    type Err = uuid::Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value.parse().map(Self)
    }
}

/// Something to do for a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    id: TaskId,
    title: String,
    note: Option<String>,
}

impl Task {
    pub const MAX_TITLE: usize = 160;
    pub const MAX_NOTE: usize = 4_000;

    /// # Errors
    ///
    /// When the title is empty, or either text is too long.
    pub fn new(id: TaskId, title: &str, note: Option<&str>) -> Result<Self, ValidationError> {
        Ok(Self {
            id,
            title: line("title", title, Self::MAX_TITLE)?,
            note: note
                .filter(|note| !note.trim().is_empty())
                .map(|note| words("note", note, Self::MAX_NOTE))
                .transpose()?,
        })
    }

    pub fn id(&self) -> TaskId {
        self.id
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
}

/// The tasks of a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    project: ProjectId,
    /// How many times it was saved: a change made on an older one is
    /// refused.
    revision: i32,
    /// In the order of [`Column::ALL`].
    columns: [Vec<Task>; 4],
}

impl Board {
    /// More would no longer be a board anyone reads.
    pub const MOST_TASKS: usize = 500;

    /// The board as it was kept, each column's tasks in order.
    pub fn restore(
        project: ProjectId,
        revision: i32,
        tasks: impl IntoIterator<Item = (Column, Task)>,
    ) -> Self {
        let mut columns = <[Vec<Task>; 4]>::default();

        for (column, task) in tasks {
            columns[column as usize].push(task);
        }

        Self {
            project,
            revision,
            columns,
        }
    }

    pub fn project(&self) -> ProjectId {
        self.project
    }

    pub fn revision(&self) -> i32 {
        self.revision
    }

    pub fn tasks(&self, column: Column) -> &[Task] {
        &self.columns[column as usize]
    }

    /// Adds a task at the end of `column`.
    ///
    /// # Errors
    ///
    /// When the board is full.
    pub fn add(&mut self, task: Task, column: Column) -> Result<(), ValidationError> {
        if self.columns.iter().map(Vec::len).sum::<usize>() >= Self::MOST_TASKS {
            return Err(ValidationError::TooManyTasks {
                most: Self::MOST_TASKS,
            });
        }

        self.columns[column as usize].push(task);
        Ok(())
    }

    /// Tells a task otherwise, where it is.
    ///
    /// # Errors
    ///
    /// When the board has no such task.
    pub fn rewrite(&mut self, task: Task) -> Result<(), ValidationError> {
        let (column, place) = self.find(task.id)?;
        self.columns[column][place] = task;
        Ok(())
    }

    /// Puts a task at `place` among the others of `column`, or at its end
    /// when it has fewer.
    ///
    /// # Errors
    ///
    /// When the board has no such task.
    pub fn move_to(
        &mut self,
        task: TaskId,
        column: Column,
        place: usize,
    ) -> Result<(), ValidationError> {
        let task = self.remove(task)?;
        let tasks = &mut self.columns[column as usize];
        tasks.insert(place.min(tasks.len()), task);
        Ok(())
    }

    /// Takes a task off the board.
    ///
    /// # Errors
    ///
    /// When the board has no such task.
    pub fn remove(&mut self, task: TaskId) -> Result<Task, ValidationError> {
        let (column, place) = self.find(task)?;
        Ok(self.columns[column].remove(place))
    }

    fn find(&self, id: TaskId) -> Result<(usize, usize), ValidationError> {
        self.columns
            .iter()
            .enumerate()
            .find_map(|(column, tasks)| {
                let place = tasks.iter().position(|task| task.id == id)?;
                Some((column, place))
            })
            .ok_or(ValidationError::UnknownTask)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(title: &str) -> Task {
        Task::new(TaskId::generate(), title, Some("  ")).expect("a task")
    }

    fn board(titles: &[&str]) -> Board {
        let tasks = titles.iter().map(|title| (Column::Todo, task(title)));
        Board::restore(ProjectId::generate(), 0, tasks)
    }

    fn titles(board: &Board, column: Column) -> Vec<&str> {
        board.tasks(column).iter().map(Task::title).collect()
    }

    #[test]
    fn every_column_reads_back_from_its_code() {
        for (at, column) in Column::ALL.into_iter().enumerate() {
            assert_eq!(column.code().parse(), Ok(column));
            assert_eq!(column as usize, at);
        }

        assert!("elsewhere".parse::<Column>().is_err());
    }

    #[test]
    fn a_task_moves_among_the_others_of_its_column() {
        let mut board = board(&["a", "b", "c"]);
        let first = board.tasks(Column::Todo)[0].id();

        board.move_to(first, Column::Todo, 1).expect("moved");
        assert_eq!(titles(&board, Column::Todo), ["b", "a", "c"]);

        board.move_to(first, Column::Todo, 99).expect("moved");
        assert_eq!(titles(&board, Column::Todo), ["b", "c", "a"]);
    }

    #[test]
    fn a_task_moves_to_another_column() {
        let mut board = board(&["a", "b"]);
        board.add(task("x"), Column::Doing).expect("added");
        let first = board.tasks(Column::Todo)[0].id();

        board.move_to(first, Column::Doing, 0).expect("moved");

        assert_eq!(titles(&board, Column::Todo), ["b"]);
        assert_eq!(titles(&board, Column::Doing), ["a", "x"]);
    }

    #[test]
    fn a_task_is_told_otherwise_where_it_is() {
        let mut board = board(&["a", "b"]);
        let first = board.tasks(Column::Todo)[0].id();
        let told = Task::new(first, "A", Some("Why")).expect("a task");

        board.rewrite(told.clone()).expect("told");

        assert_eq!(board.tasks(Column::Todo)[0], told);
        assert_eq!(board.remove(first), Ok(told.clone()));
        assert_eq!(board.rewrite(told), Err(ValidationError::UnknownTask));
    }

    #[test]
    fn a_full_board_takes_no_more() {
        let mut board = board(&["a"; Board::MOST_TASKS]);

        assert!(matches!(
            board.add(task("x"), Column::Done),
            Err(ValidationError::TooManyTasks { .. })
        ));
    }
}
