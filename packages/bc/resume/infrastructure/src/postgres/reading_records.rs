use sk_kernel::{Person, PersonalRecords, Records, RepositoryError};
use sqlx::PgPool;
use sqlx::types::Json;

/// The presentations' share of what the site keeps about a person: when they
/// read those sent to them, for how long, and what they downloaded.
#[derive(Debug, Clone)]
pub struct PgReadingRecords {
    pool: PgPool,
}

impl PgReadingRecords {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl PersonalRecords for PgReadingRecords {
    async fn gather(&self, person: &Person) -> Result<Records, RepositoryError> {
        let Json(records): Json<Records> = sqlx::query_scalar(
            r"SELECT jsonb_build_object(
                'presentation_visits', (SELECT coalesce(jsonb_agg(jsonb_build_object('presentation', title, 'at', viewed_at) ORDER BY viewed_at), '[]')
                    FROM presentation_views JOIN presentation_snapshots USING (snapshot_id)
                    WHERE account_id = $1),
                'presentation_readings', (SELECT coalesce(jsonb_agg(jsonb_build_object('presentation', title, 'part', spot, 'seconds', seconds,
                        'projects_opened', opens, 'last_at', last_at) ORDER BY last_at), '[]')
                    FROM presentation_readings JOIN presentation_snapshots USING (snapshot_id)
                    WHERE account_id = $1),
                'presentation_downloads', (SELECT coalesce(jsonb_agg(jsonb_build_object('presentation', title, 'at', downloaded_at) ORDER BY downloaded_at), '[]')
                    FROM presentation_downloads JOIN presentation_snapshots USING (snapshot_id)
                    WHERE account_id = $1))",
        )
        .bind(person.account)
        .fetch_one(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(records)
    }

    async fn erase(&self, person: &Person) -> Result<(), RepositoryError> {
        for forget in [
            "DELETE FROM presentation_views WHERE account_id = $1",
            "DELETE FROM presentation_readings WHERE account_id = $1",
            "DELETE FROM presentation_downloads WHERE account_id = $1",
        ] {
            sqlx::query(forget)
                .bind(person.account)
                .execute(&self.pool)
                .await
                .map_err(RepositoryError::storage)?;
        }

        Ok(())
    }
}
