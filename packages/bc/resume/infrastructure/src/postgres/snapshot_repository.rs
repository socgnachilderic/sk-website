use chrono::{DateTime, Utc};
use resume_domain::{
    PresentationId, PresentationSnapshot, SnapshotContent, SnapshotId, SnapshotRepository,
    ViewEvent,
};
use sk_kernel::{Language, RepositoryError};
use sqlx::PgPool;
use sqlx::types::Json;
use uuid::Uuid;

/// [`SnapshotRepository`] backed by the `presentation_snapshots` and
/// `presentation_views` tables.
#[derive(Debug, Clone)]
pub struct PgSnapshotRepository {
    pool: PgPool,
}

impl PgSnapshotRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(Debug, sqlx::FromRow)]
struct SnapshotRow {
    snapshot_id: Uuid,
    presentation_id: Option<Uuid>,
    language: String,
    title: String,
    content: Json<SnapshotContent>,
    sent_at: DateTime<Utc>,
}

impl TryFrom<SnapshotRow> for PresentationSnapshot {
    type Error = RepositoryError;

    fn try_from(row: SnapshotRow) -> Result<Self, Self::Error> {
        let language = row.language.parse::<Language>().map_err(|error| {
            RepositoryError::CorruptedRecord(format!("snapshot {}: {error}", row.snapshot_id))
        })?;
        Ok(Self {
            id: SnapshotId::from_uuid(row.snapshot_id),
            presentation: row.presentation_id.map(PresentationId::from_uuid),
            language,
            title: row.title,
            sent_at: row.sent_at,
            content: row.content.0,
        })
    }
}

impl SnapshotRepository for PgSnapshotRepository {
    async fn add(&self, snapshot: &PresentationSnapshot) -> Result<(), RepositoryError> {
        sqlx::query(
            "INSERT INTO presentation_snapshots \
             (snapshot_id, presentation_id, language, title, content, sent_at) \
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(snapshot.id.as_uuid())
        .bind(snapshot.presentation.map(PresentationId::as_uuid))
        .bind(snapshot.language.code())
        .bind(&snapshot.title)
        .bind(Json(&snapshot.content))
        .bind(snapshot.sent_at)
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn find(&self, id: SnapshotId) -> Result<Option<PresentationSnapshot>, RepositoryError> {
        sqlx::query_as::<_, SnapshotRow>(
            "SELECT snapshot_id, presentation_id, language, title, content, sent_at \
             FROM presentation_snapshots WHERE snapshot_id = $1",
        )
        .bind(id.as_uuid())
        .fetch_optional(&self.pool)
        .await
        .map_err(RepositoryError::storage)?
        .map(PresentationSnapshot::try_from)
        .transpose()
    }

    async fn of_presentation(
        &self,
        presentation: PresentationId,
    ) -> Result<Vec<PresentationSnapshot>, RepositoryError> {
        sqlx::query_as::<_, SnapshotRow>(
            "SELECT snapshot_id, presentation_id, language, title, content, sent_at \
             FROM presentation_snapshots WHERE presentation_id = $1 \
             ORDER BY sent_at DESC, snapshot_id",
        )
        .bind(presentation.as_uuid())
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?
        .into_iter()
        .map(PresentationSnapshot::try_from)
        .collect()
    }

    async fn record_view(&self, view: ViewEvent) -> Result<(), RepositoryError> {
        sqlx::query(
            "INSERT INTO presentation_views (snapshot_id, account_id, viewed_at) \
             VALUES ($1, $2, $3)",
        )
        .bind(view.snapshot.as_uuid())
        .bind(view.account)
        .bind(view.viewed_at)
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn views(&self, snapshot: SnapshotId) -> Result<Vec<ViewEvent>, RepositoryError> {
        let rows = sqlx::query_as::<_, ViewRow>(
            "SELECT account_id, viewed_at FROM presentation_views \
             WHERE snapshot_id = $1 ORDER BY viewed_at DESC",
        )
        .bind(snapshot.as_uuid())
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(rows
            .into_iter()
            .map(|row| ViewEvent {
                snapshot,
                account: row.account_id,
                viewed_at: row.viewed_at,
            })
            .collect())
    }
}

#[derive(sqlx::FromRow)]
struct ViewRow {
    account_id: Uuid,
    viewed_at: DateTime<Utc>,
}
