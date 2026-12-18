use chrono::{DateTime, Utc};
use identity_domain::access::{Failures, SecretHash, ThrottleRepository};
use sk_kernel::RepositoryError;
use sqlx::PgPool;

/// [`ThrottleRepository`] backed by the `sign_in_failures` table.
#[derive(Debug, Clone)]
pub struct PgThrottleRepository {
    pool: PgPool,
}

impl PgThrottleRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(Debug, sqlx::FromRow)]
struct FailuresRow {
    failures: i32,
    last_failed_at: DateTime<Utc>,
}

impl TryFrom<FailuresRow> for Failures {
    type Error = RepositoryError;

    fn try_from(row: FailuresRow) -> Result<Self, Self::Error> {
        Ok(Self {
            count: u32::try_from(row.failures).map_err(|error| {
                RepositoryError::CorruptedRecord(format!("sign-in failures: {error}"))
            })?,
            last_at: row.last_failed_at,
        })
    }
}

impl ThrottleRepository for PgThrottleRepository {
    async fn failures(
        &self,
        key: SecretHash,
        now: DateTime<Utc>,
    ) -> Result<Option<Failures>, RepositoryError> {
        sqlx::query_as::<_, FailuresRow>(
            "SELECT failures, last_failed_at FROM sign_in_failures \
             WHERE attempter_hash = $1 AND last_failed_at > $2",
        )
        .bind(key.as_bytes())
        .bind(now - Failures::MEMORY)
        .fetch_optional(&self.pool)
        .await
        .map_err(RepositoryError::storage)?
        .map(Failures::try_from)
        .transpose()
    }

    async fn record_failure(
        &self,
        key: SecretHash,
        now: DateTime<Utc>,
    ) -> Result<Failures, RepositoryError> {
        let forgotten = now - Failures::MEMORY;
        // The counts nobody added to for a day are no longer worth keeping.
        sqlx::query("DELETE FROM sign_in_failures WHERE last_failed_at <= $1")
            .bind(forgotten)
            .execute(&self.pool)
            .await
            .map_err(RepositoryError::storage)?;
        sqlx::query_as::<_, FailuresRow>(
            "INSERT INTO sign_in_failures (attempter_hash, failures, last_failed_at) \
             VALUES ($1, 1, $2) \
             ON CONFLICT (attempter_hash) DO UPDATE SET \
                 failures = CASE WHEN sign_in_failures.last_failed_at > $3 \
                     THEN sign_in_failures.failures + 1 ELSE 1 END, \
                 last_failed_at = EXCLUDED.last_failed_at \
             RETURNING failures, last_failed_at",
        )
        .bind(key.as_bytes())
        .bind(now)
        .bind(forgotten)
        .fetch_one(&self.pool)
        .await
        .map_err(RepositoryError::storage)?
        .try_into()
    }

    async fn forget(&self, key: SecretHash) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM sign_in_failures WHERE attempter_hash = $1")
            .bind(key.as_bytes())
            .execute(&self.pool)
            .await
            .map_err(RepositoryError::storage)?;
        Ok(())
    }
}
