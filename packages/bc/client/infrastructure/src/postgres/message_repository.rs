use std::collections::HashMap;

use chrono::{DateTime, Utc};
use client_domain::{Message, MessageId, MessageRepository, ProjectId, Reader};
use sk_kernel::RepositoryError;
use sqlx::PgPool;
use uuid::Uuid;

use super::{corrupted, signature, signed};

#[derive(Debug, sqlx::FromRow)]
struct MessageRow {
    message_id: Uuid,
    sent_at: DateTime<Utc>,
    client_id: Option<Uuid>,
    client_name: Option<String>,
    text: String,
}

impl TryFrom<MessageRow> for Message {
    type Error = RepositoryError;

    fn try_from(row: MessageRow) -> Result<Self, RepositoryError> {
        Self::restore(
            MessageId::from_uuid(row.message_id),
            signed(row.client_id, row.client_name),
            &row.text,
            row.sent_at,
        )
        .map_err(|error| corrupted(&error))
    }
}

/// [`MessageRepository`] backed by the `client_messages` table.
#[derive(Debug, Clone)]
pub struct PgMessageRepository {
    pool: PgPool,
}

impl PgMessageRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl MessageRepository for PgMessageRepository {
    async fn add(&self, project: ProjectId, message: &Message) -> Result<(), RepositoryError> {
        let (client, name) = signature(message.by());

        sqlx::query(
            "INSERT INTO client_messages \
                 (message_id, project_id, sent_at, client_id, client_name, text) \
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(message.id().as_uuid())
        .bind(project.as_uuid())
        .bind(message.at())
        .bind(client)
        .bind(name)
        .bind(message.text())
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn page(
        &self,
        project: ProjectId,
        before: Option<DateTime<Utc>>,
        most: usize,
    ) -> Result<Vec<Message>, RepositoryError> {
        let rows = sqlx::query_as::<_, MessageRow>(
            "SELECT message_id, sent_at, client_id, client_name, text \
             FROM client_messages \
             WHERE project_id = $1 AND ($2::timestamptz IS NULL OR sent_at < $2) \
             ORDER BY sent_at DESC, message_id LIMIT $3",
        )
        .bind(project.as_uuid())
        .bind(before)
        .bind(i64::try_from(most).unwrap_or(i64::MAX))
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        rows.into_iter().rev().map(Message::try_from).collect()
    }

    async fn unread(&self, reader: Reader) -> Result<HashMap<ProjectId, usize>, RepositoryError> {
        let (owner, account) = match reader {
            Reader::Owner(account) => (true, account),
            Reader::Client(account) => (false, account),
        };

        let rows = sqlx::query_as::<_, (Uuid, i64)>(
            "SELECT m.project_id, count(*) FROM client_messages m \
             JOIN client_projects p USING (project_id) \
             LEFT JOIN client_project_followers f \
                 ON f.project_id = m.project_id AND f.account_id = $1 \
             WHERE (f.read_until IS NULL OR m.sent_at > f.read_until) \
               AND CASE WHEN $2 THEN m.client_id IS NOT NULL \
                   ELSE m.client_id IS DISTINCT FROM $1 AND EXISTS ( \
                       SELECT 1 FROM organisation_members o \
                       WHERE o.organisation_id = p.organisation_id AND o.account_id = $1) \
                   END \
             GROUP BY m.project_id",
        )
        .bind(account)
        .bind(owner)
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(rows
            .into_iter()
            .map(|(project, count)| {
                (
                    ProjectId::from_uuid(project),
                    usize::try_from(count).unwrap_or_default(),
                )
            })
            .collect())
    }
}
