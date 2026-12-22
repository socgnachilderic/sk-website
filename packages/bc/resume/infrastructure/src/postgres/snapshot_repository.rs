use chrono::{DateTime, Utc};
use resume_domain::{
    DownloadEvent, PresentationId, PresentationSnapshot, ReadingEvent, ReadingSpot,
    SnapshotContent, SnapshotId, SnapshotRepository, SpotReading, ViewEvent,
};
use sk_kernel::{Language, RepositoryError};
use sqlx::PgPool;
use sqlx::types::Json;
use uuid::Uuid;

/// [`SnapshotRepository`] backed by the `presentation_snapshots`,
/// `presentation_views` and `presentation_readings` tables.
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

    async fn record_download(&self, download: DownloadEvent) -> Result<(), RepositoryError> {
        sqlx::query(
            "INSERT INTO presentation_downloads (snapshot_id, account_id, downloaded_at) \
             VALUES ($1, $2, $3)",
        )
        .bind(download.snapshot.as_uuid())
        .bind(download.account)
        .bind(download.downloaded_at)
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn downloads(&self, snapshot: SnapshotId) -> Result<Vec<DownloadEvent>, RepositoryError> {
        let rows = sqlx::query_as::<_, DownloadRow>(
            "SELECT account_id, downloaded_at FROM presentation_downloads \
             WHERE snapshot_id = $1 ORDER BY downloaded_at DESC",
        )
        .bind(snapshot.as_uuid())
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(rows
            .into_iter()
            .map(|row| DownloadEvent {
                snapshot,
                account: row.account_id,
                downloaded_at: row.downloaded_at,
            })
            .collect())
    }

    async fn record_reading(&self, reading: ReadingEvent) -> Result<(), RepositoryError> {
        sqlx::query(
            "INSERT INTO presentation_readings \
                 (snapshot_id, account_id, spot, seconds, opens, last_at) \
             VALUES ($1, $2, $3, $4, $5, $6) \
             ON CONFLICT (snapshot_id, account_id, spot) DO UPDATE SET \
                 seconds = presentation_readings.seconds + EXCLUDED.seconds, \
                 opens = presentation_readings.opens + EXCLUDED.opens, \
                 last_at = GREATEST(presentation_readings.last_at, EXCLUDED.last_at)",
        )
        .bind(reading.snapshot.as_uuid())
        .bind(reading.account)
        .bind(reading.spot.to_string())
        .bind(i32::try_from(reading.seconds).unwrap_or(i32::MAX))
        .bind(i32::from(reading.opened))
        .bind(reading.at)
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn readings(&self, snapshot: SnapshotId) -> Result<Vec<SpotReading>, RepositoryError> {
        sqlx::query_as::<_, ReadingRow>(
            "SELECT account_id, spot, seconds, opens, last_at FROM presentation_readings \
             WHERE snapshot_id = $1 ORDER BY last_at DESC",
        )
        .bind(snapshot.as_uuid())
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?
        .into_iter()
        .map(SpotReading::try_from)
        .collect()
    }
}

#[derive(sqlx::FromRow)]
struct ReadingRow {
    account_id: Uuid,
    spot: String,
    seconds: i32,
    opens: i32,
    last_at: DateTime<Utc>,
}

impl TryFrom<ReadingRow> for SpotReading {
    type Error = RepositoryError;

    fn try_from(row: ReadingRow) -> Result<Self, Self::Error> {
        let corrupted = |what: &str| RepositoryError::CorruptedRecord(format!("reading: {what}"));
        Ok(Self {
            account: row.account_id,
            spot: row
                .spot
                .parse::<ReadingSpot>()
                .map_err(|error| corrupted(&error.to_string()))?,
            seconds: u32::try_from(row.seconds).map_err(|_| corrupted("negative seconds"))?,
            opens: u32::try_from(row.opens).map_err(|_| corrupted("negative opens"))?,
            last_at: row.last_at,
        })
    }
}

#[derive(sqlx::FromRow)]
struct ViewRow {
    account_id: Uuid,
    viewed_at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct DownloadRow {
    account_id: Uuid,
    downloaded_at: DateTime<Utc>,
}
