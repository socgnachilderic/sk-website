use chrono::{DateTime, Utc};
use resume_domain::{Availability, AvailabilityRepository};
use sk_kernel::RepositoryError;
use sqlx::PgPool;

/// [`AvailabilityRepository`] backed by the `availabilities` table.
#[derive(Debug, Clone)]
pub struct PgAvailabilityRepository {
    pool: PgPool,
}

impl PgAvailabilityRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(Debug, sqlx::FromRow)]
struct AvailabilityRow {
    kind: String,
    status: String,
    updated_at: DateTime<Utc>,
}

impl TryFrom<AvailabilityRow> for Availability {
    type Error = RepositoryError;

    fn try_from(row: AvailabilityRow) -> Result<Self, Self::Error> {
        let corrupted = |error: resume_domain::UnknownCode| {
            RepositoryError::CorruptedRecord(format!("availability `{}`: {error}", row.kind))
        };
        Ok(Self {
            kind: row.kind.parse().map_err(corrupted)?,
            status: row.status.parse().map_err(corrupted)?,
            updated_at: row.updated_at,
        })
    }
}

impl AvailabilityRepository for PgAvailabilityRepository {
    async fn all(&self) -> Result<Vec<Availability>, RepositoryError> {
        sqlx::query_as::<_, AvailabilityRow>("SELECT kind, status, updated_at FROM availabilities")
            .fetch_all(&self.pool)
            .await
            .map_err(RepositoryError::storage)?
            .into_iter()
            .map(Availability::try_from)
            .collect()
    }

    async fn save(&self, availability: &Availability) -> Result<(), RepositoryError> {
        sqlx::query(
            "INSERT INTO availabilities (kind, status, updated_at) VALUES ($1, $2, $3) \
             ON CONFLICT (kind) DO UPDATE SET status = $2, updated_at = $3",
        )
        .bind(availability.kind.code())
        .bind(availability.status.code())
        .bind(availability.updated_at)
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(())
    }
}
