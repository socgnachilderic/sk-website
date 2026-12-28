use client_domain::{Board, BoardRepository, Column, ProjectId, Saved, Task, TaskId};
use sk_kernel::RepositoryError;
use sqlx::PgPool;
use uuid::Uuid;

use super::corrupted;

#[derive(Debug, sqlx::FromRow)]
struct TaskRow {
    task_id: Uuid,
    board_column: String,
    title: String,
    note: Option<String>,
}

impl TryFrom<TaskRow> for (Column, Task) {
    type Error = RepositoryError;

    fn try_from(row: TaskRow) -> Result<Self, RepositoryError> {
        let column = row
            .board_column
            .parse()
            .map_err(|error| RepositoryError::CorruptedRecord(format!("a task: {error}")))?;
        let id = TaskId::from_uuid(row.task_id);
        let task = Task::new(id, &row.title, row.note.as_deref()).map_err(|e| corrupted(&e))?;
        Ok((column, task))
    }
}

/// [`BoardRepository`] backed by the `client_tasks` table.
#[derive(Debug, Clone)]
pub struct PgBoardRepository {
    pool: PgPool,
}

impl PgBoardRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl BoardRepository for PgBoardRepository {
    async fn find(&self, project: ProjectId) -> Result<Board, RepositoryError> {
        // The revision is read first: tasks saved in between make the next
        // save refused, never kept over what was not read.
        let revision = sqlx::query_scalar::<_, i32>(
            "SELECT board_revision FROM client_projects WHERE project_id = $1",
        )
        .bind(project.as_uuid())
        .fetch_optional(&self.pool)
        .await
        .map_err(RepositoryError::storage)?
        .unwrap_or_default();
        let tasks = sqlx::query_as::<_, TaskRow>(
            "SELECT task_id, board_column, title, note FROM client_tasks \
             WHERE project_id = $1 ORDER BY board_column, position",
        )
        .bind(project.as_uuid())
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?
        .into_iter()
        .map(TryInto::try_into)
        .collect::<Result<Vec<(Column, Task)>, _>>()?;
        Ok(Board::restore(project, revision, tasks))
    }

    async fn save(&self, board: &Board) -> Result<Saved, RepositoryError> {
        let project = board.project().as_uuid();
        let mut transaction = self.pool.begin().await.map_err(RepositoryError::storage)?;
        // Holds the board until the end: of two saves at once, the second
        // finds a newer revision.
        let current = sqlx::query(
            "UPDATE client_projects SET board_revision = board_revision + 1 \
             WHERE project_id = $1 AND board_revision = $2",
        )
        .bind(project)
        .bind(board.revision())
        .execute(&mut *transaction)
        .await
        .map_err(RepositoryError::storage)?;

        if current.rows_affected() == 0 {
            return Ok(Saved::Outdated);
        }

        sqlx::query("DELETE FROM client_tasks WHERE project_id = $1")
            .bind(project)
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;

        for column in Column::ALL {
            let tasks = board.tasks(column);
            sqlx::query(
                "INSERT INTO client_tasks (task_id, project_id, board_column, position, title, note) \
                 SELECT task, $1, $2, place, title, note \
                 FROM UNNEST($3::uuid[], $4::text[], $5::text[]) \
                     WITH ORDINALITY AS given (task, title, note, place)",
            )
            .bind(project)
            .bind(column.code())
            .bind(tasks.iter().map(|task| task.id().as_uuid()).collect::<Vec<_>>())
            .bind(tasks.iter().map(Task::title).collect::<Vec<_>>())
            .bind(tasks.iter().map(Task::note).collect::<Vec<_>>())
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;
        }

        transaction
            .commit()
            .await
            .map_err(RepositoryError::storage)?;
        Ok(Saved::Kept)
    }
}
