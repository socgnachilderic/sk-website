use std::collections::HashMap;

use chrono::{DateTime, Utc};
use client_domain::{
    Author, Deliverable, Event, EventKind, Note, OrganisationId, Phase, Project, ProjectId,
    ProjectRepository, Saved, ValidationError,
};
use serde::{Deserialize, Serialize};
use sk_kernel::RepositoryError;
use sqlx::types::Json;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::corrupted;
use super::message_repository::signed;

#[derive(Debug, sqlx::FromRow)]
struct ProjectRow {
    project_id: Uuid,
    organisation_id: Uuid,
    name: String,
    summary: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct StoredDeliverable {
    title: String,
    link: Option<String>,
}

#[derive(Debug, sqlx::FromRow)]
struct EventRow {
    project_id: Uuid,
    occurred_at: DateTime<Utc>,
    client_id: Option<Uuid>,
    client_name: Option<String>,
    kind: String,
    phase: Option<String>,
    note: Option<String>,
    deliverables: Option<Json<Vec<StoredDeliverable>>>,
}

impl TryFrom<EventRow> for Event {
    type Error = RepositoryError;

    fn try_from(row: EventRow) -> Result<Self, RepositoryError> {
        let unreadable = || {
            RepositoryError::CorruptedRecord(format!(
                "a `{}` line of a project's history",
                row.kind
            ))
        };
        let note = Note::optional(row.note.as_deref()).map_err(|error| corrupted(&error))?;

        let kind = match row.kind.as_str() {
            "opened" => EventKind::Opened,
            "started" => EventKind::Started(
                row.phase
                    .as_deref()
                    .and_then(|phase| phase.parse::<Phase>().ok())
                    .ok_or_else(unreadable)?,
            ),
            "submitted" => EventKind::Submitted(
                row.deliverables
                    .as_ref()
                    .ok_or_else(unreadable)?
                    .iter()
                    .map(|given| Deliverable::new(&given.title, given.link.as_deref()))
                    .collect::<Result<_, ValidationError>>()
                    .map_err(|error| corrupted(&error))?,
            ),
            "changes_asked" => EventKind::ChangesAsked(note.ok_or_else(unreadable)?),
            "approved" => EventKind::Approved,
            "stopped" => EventKind::Stopped(note),
            "resumed" => EventKind::Resumed,
            "reviewed" => EventKind::Reviewed(note.ok_or_else(unreadable)?),
            "renamed" => EventKind::Renamed(note.map(|name| name.as_str().to_owned())),
            _ => return Err(unreadable()),
        };

        Ok(Self {
            at: row.occurred_at,
            by: signed(row.client_id, row.client_name),
            kind,
        })
    }
}

/// [`ProjectRepository`] backed by the `client_projects` and
/// `client_project_events` tables.
#[derive(Debug, Clone)]
pub struct PgProjectRepository {
    pool: PgPool,
}

impl PgProjectRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// The projects of these rows, with their history, the latest opened
    /// first.
    async fn whole(&self, rows: Vec<ProjectRow>) -> Result<Vec<Project>, RepositoryError> {
        let ids: Vec<Uuid> = rows.iter().map(|row| row.project_id).collect();
        let events = sqlx::query_as::<_, EventRow>(
            "SELECT project_id, occurred_at, client_id, client_name, kind, phase, note, \
                    deliverables \
             FROM client_project_events WHERE project_id = ANY($1) \
             ORDER BY project_id, position",
        )
        .bind(ids)
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        let mut histories = HashMap::<Uuid, Vec<Event>>::new();

        for row in events {
            histories
                .entry(row.project_id)
                .or_default()
                .push(Event::try_from(row)?);
        }

        let mut projects = rows
            .into_iter()
            .map(|row| {
                Project::restore(
                    ProjectId::from_uuid(row.project_id),
                    OrganisationId::from_uuid(row.organisation_id),
                    &row.name,
                    row.summary.as_deref(),
                    histories.remove(&row.project_id).unwrap_or_default(),
                )
                .map_err(|error| corrupted(&error))
            })
            .collect::<Result<Vec<_>, _>>()?;
        projects.sort_by_key(|project| {
            std::cmp::Reverse(project.history().first().map(|event| event.at))
        });
        Ok(projects)
    }
}

/// Adds a line to a history; `false` when its place is taken.
async fn add(
    project: ProjectId,
    position: usize,
    event: &Event,
    transaction: &mut Transaction<'_, Postgres>,
) -> Result<bool, RepositoryError> {
    let (client, name) = match &event.by {
        Author::Owner => (None, None),
        Author::Client { account, name } => (Some(*account), Some(name.as_str())),
    };

    let phase = match event.kind {
        EventKind::Started(phase) => Some(phase.code()),
        _ => None,
    };

    let note = match &event.kind {
        EventKind::ChangesAsked(note)
        | EventKind::Reviewed(note)
        | EventKind::Stopped(Some(note)) => Some(note.as_str()),
        EventKind::Renamed(name) => name.as_deref(),
        _ => None,
    };

    let deliverables = match &event.kind {
        EventKind::Submitted(deliverables) => Some(Json(
            deliverables
                .iter()
                .map(|deliverable| StoredDeliverable {
                    title: deliverable.title().to_owned(),
                    link: deliverable.link().map(str::to_owned),
                })
                .collect::<Vec<_>>(),
        )),
        _ => None,
    };

    let position = i32::try_from(position).map_err(RepositoryError::storage)?;
    let added = sqlx::query(
        "INSERT INTO client_project_events (project_id, position, occurred_at, client_id, \
             client_name, kind, phase, note, deliverables) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) ON CONFLICT DO NOTHING",
    )
    .bind(project.as_uuid())
    .bind(position)
    .bind(event.at)
    .bind(client)
    .bind(name)
    .bind(event.kind.code())
    .bind(phase)
    .bind(note)
    .bind(deliverables)
    .execute(&mut **transaction)
    .await
    .map_err(RepositoryError::storage)?;
    Ok(added.rows_affected() == 1)
}

impl ProjectRepository for PgProjectRepository {
    async fn save(&self, project: &Project, known: usize) -> Result<Saved, RepositoryError> {
        let mut transaction = self.pool.begin().await.map_err(RepositoryError::storage)?;
        sqlx::query(
            "INSERT INTO client_projects (project_id, organisation_id, name, summary) \
             VALUES ($1, $2, $3, $4) \
             ON CONFLICT (project_id) DO UPDATE SET name = $3, summary = $4",
        )
        .bind(project.id().as_uuid())
        .bind(project.organisation().as_uuid())
        .bind(project.name())
        .bind(project.summary())
        .execute(&mut *transaction)
        .await
        .map_err(RepositoryError::storage)?;

        for (position, event) in project.history().iter().enumerate().skip(known) {
            if !add(project.id(), position, event, &mut transaction).await? {
                transaction
                    .rollback()
                    .await
                    .map_err(RepositoryError::storage)?;
                return Ok(Saved::Outdated);
            }
        }

        transaction
            .commit()
            .await
            .map_err(RepositoryError::storage)?;
        Ok(Saved::Kept)
    }

    async fn remove(&self, id: ProjectId) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM client_projects WHERE project_id = $1")
            .bind(id.as_uuid())
            .execute(&self.pool)
            .await
            .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn find(&self, id: ProjectId) -> Result<Option<Project>, RepositoryError> {
        let rows = sqlx::query_as::<_, ProjectRow>(
            "SELECT project_id, organisation_id, name, summary FROM client_projects \
             WHERE project_id = $1",
        )
        .bind(id.as_uuid())
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(self.whole(rows).await?.pop())
    }

    async fn of_organisations(
        &self,
        organisations: &[OrganisationId],
    ) -> Result<Vec<Project>, RepositoryError> {
        let ids: Vec<Uuid> = organisations.iter().map(|id| id.as_uuid()).collect();
        let rows = sqlx::query_as::<_, ProjectRow>(
            "SELECT project_id, organisation_id, name, summary FROM client_projects \
             WHERE organisation_id = ANY($1)",
        )
        .bind(ids)
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        self.whole(rows).await
    }

    async fn moved_since(&self, since: DateTime<Utc>) -> Result<Vec<Project>, RepositoryError> {
        let rows = sqlx::query_as::<_, ProjectRow>(
            "SELECT project_id, organisation_id, name, summary FROM client_projects p \
             WHERE EXISTS (SELECT 1 FROM client_project_events e \
                 WHERE e.project_id = p.project_id AND e.occurred_at > $1)",
        )
        .bind(since)
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        self.whole(rows).await
    }
}
