//! The owner's board for a project: what is to be done, in columns. Only
//! the owner reads it or changes it.

use std::sync::Arc;

use client_domain::{
    Board, BoardRepository, Column, OrganisationRepository, ProjectRepository, Saved, Task, TaskId,
    ValidationError,
};
use sk_kernel::{Actor, AuditNote, Audited, CommandHandler, Grant, QueryHandler, Subject};

use crate::projects::project_for;
use crate::{BoardDto, ClientError};

/// How many times a change is tried again when another one came first.
const TRIES: usize = 5;

/// The use cases about boards, over the projects they belong to.
#[derive(Debug)]
pub struct BoardHandler<B, P, O> {
    boards: Arc<B>,
    projects: Arc<P>,
    organisations: Arc<O>,
}

impl<B, P, O> BoardHandler<B, P, O> {
    pub fn new(boards: Arc<B>, projects: Arc<P>, organisations: Arc<O>) -> Self {
        Self {
            boards,
            projects,
            organisations,
        }
    }
}

impl<B, P, O> BoardHandler<B, P, O>
where
    B: BoardRepository,
    P: ProjectRepository,
    O: OrganisationRepository,
{
    async fn board(&self, actor: &Actor, project: &str) -> Result<(Board, String), ClientError> {
        actor.require(Grant::Owner)?;
        let (project, organisation) = project_for(
            self.projects.as_ref(),
            self.organisations.as_ref(),
            actor,
            project,
        )
        .await?;
        let label = format!("{} · {}", organisation.name(), project.name());
        Ok((self.boards.find(project.id()).await?, label))
    }
}

/// The tasks of a project, for the owner.
#[derive(Debug, Clone)]
pub struct GetBoard {
    pub actor: Actor,
    pub project: String,
}

impl<B, P, O> QueryHandler<GetBoard> for BoardHandler<B, P, O>
where
    B: BoardRepository,
    P: ProjectRepository,
    O: OrganisationRepository,
{
    type Output = BoardDto;
    type Error = ClientError;

    async fn handle(&self, query: GetBoard) -> Result<BoardDto, ClientError> {
        let (board, project) = self.board(&query.actor, &query.project).await?;
        Ok(BoardDto::of(&board, project))
    }
}

/// A change of the board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BoardChange {
    /// A new task, at the end of a column.
    Add {
        title: String,
        note: Option<String>,
        column: Column,
    },
    /// A task told otherwise.
    Rewrite {
        task: String,
        title: String,
        note: Option<String>,
    },
    /// A task put at `place` among the others of a column.
    Move {
        task: String,
        column: Column,
        place: usize,
    },
    Remove {
        task: String,
    },
}

fn named(task: &str) -> Result<TaskId, ValidationError> {
    task.parse().map_err(|_| ValidationError::UnknownTask)
}

impl BoardChange {
    fn apply(&self, board: &mut Board) -> Result<(), ValidationError> {
        match self {
            Self::Add {
                title,
                note,
                column,
            } => {
                let task = Task::new(TaskId::generate(), title, note.as_deref())?;
                board.add(task, *column)
            }
            Self::Rewrite { task, title, note } => {
                board.rewrite(Task::new(named(task)?, title, note.as_deref())?)
            }
            Self::Move {
                task,
                column,
                place,
            } => board.move_to(named(task)?, *column, *place),
            Self::Remove { task } => board.remove(named(task)?).map(|_| ()),
        }
    }
}

/// The owner changes a project's board, and reads it as it is then.
#[derive(Debug, Clone)]
pub struct ChangeBoard {
    pub actor: Actor,
    pub project: String,
    pub change: BoardChange,
}

/// The journal says a project's tasks changed, not each card's every move.
impl Audited<BoardDto> for ChangeBoard {
    fn audit(&self) -> AuditNote {
        AuditNote::new(
            &self.actor,
            "tasks_changed",
            Subject::new("project", &self.project),
        )
    }

    fn complete(note: &mut AuditNote, output: &BoardDto) {
        note.label.clone_from(&output.project);
    }
}

impl<B, P, O> CommandHandler<ChangeBoard> for BoardHandler<B, P, O>
where
    B: BoardRepository,
    P: ProjectRepository,
    O: OrganisationRepository,
{
    type Output = BoardDto;
    type Error = ClientError;

    async fn handle(&self, command: ChangeBoard) -> Result<BoardDto, ClientError> {
        // A change says what to do, not what the board becomes: it holds
        // just as well on a board another window changed meanwhile.
        for _ in 0..TRIES {
            let (mut board, project) = self.board(&command.actor, &command.project).await?;
            command.change.apply(&mut board)?;

            if self.boards.save(&board).await? == Saved::Kept {
                let kept = self.boards.find(board.project()).await?;
                return Ok(BoardDto::of(&kept, project));
            }
        }

        Err(ValidationError::ChangedSince.into())
    }
}
