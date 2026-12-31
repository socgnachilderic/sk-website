use chrono::{DateTime, Utc};
use client_domain::{ActivityRepository, News, ProjectId, What};
use sk_kernel::RepositoryError;
use sqlx::PgPool;
use uuid::Uuid;

use super::signed;

/// A message (`text`), or a version of a document (`name` and `number`).
#[derive(Debug, sqlx::FromRow)]
struct ActivityRow {
    project_id: Uuid,
    at: DateTime<Utc>,
    client_id: Option<Uuid>,
    client_name: Option<String>,
    text: Option<String>,
    name: Option<String>,
    number: Option<i32>,
}

impl From<ActivityRow> for (ProjectId, News) {
    fn from(row: ActivityRow) -> Self {
        let what = match row.name {
            Some(name) => What::Deposited {
                name,
                version: row
                    .number
                    .and_then(|number| usize::try_from(number).ok())
                    .unwrap_or(1),
            },
            None => What::Said(row.text.unwrap_or_default()),
        };

        (
            ProjectId::from_uuid(row.project_id),
            News {
                at: row.at,
                by: signed(row.client_id, row.client_name),
                what,
            },
        )
    }
}

/// [`ActivityRepository`] over the messages and the documents.
#[derive(Debug, Clone)]
pub struct PgActivityRepository {
    pool: PgPool,
}

impl PgActivityRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// What was exchanged after `since`, on one project or on any.
    async fn read(
        &self,
        project: Option<ProjectId>,
        since: Option<DateTime<Utc>>,
    ) -> Result<Vec<(ProjectId, News)>, RepositoryError> {
        let rows = sqlx::query_as::<_, ActivityRow>(
            "SELECT project_id, sent_at AS at, client_id, client_name, left(text, 1000) AS text, \
                    NULL AS name, NULL::integer AS number \
             FROM client_messages \
             WHERE ($1::uuid IS NULL OR project_id = $1) \
               AND ($2::timestamptz IS NULL OR sent_at > $2) \
             UNION ALL \
             SELECT project_id, deposited_at, client_id, client_name, NULL, name, number \
             FROM client_document_versions JOIN client_documents USING (document_id) \
             WHERE ($1::uuid IS NULL OR project_id = $1) \
               AND ($2::timestamptz IS NULL OR deposited_at > $2) \
             ORDER BY at",
        )
        .bind(project.map(ProjectId::as_uuid))
        .bind(since)
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(rows.into_iter().map(Into::into).collect())
    }
}

impl ActivityRepository for PgActivityRepository {
    async fn of_project(&self, project: ProjectId) -> Result<Vec<News>, RepositoryError> {
        let exchanged = self.read(Some(project), None).await?;
        Ok(exchanged.into_iter().map(|(_, news)| news).collect())
    }

    async fn since(&self, since: DateTime<Utc>) -> Result<Vec<(ProjectId, News)>, RepositoryError> {
        self.read(None, Some(since)).await
    }
}
