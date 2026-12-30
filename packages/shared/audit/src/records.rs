use sk_kernel::{Person, PersonalRecords, Records, RepositoryError};
use sqlx::PgPool;
use sqlx::types::Json;

/// The journal's share of what the site keeps about a person: the lines they
/// wrote by acting, and those that name them.
#[derive(Debug, Clone)]
pub struct PgJournalRecords {
    pool: PgPool,
}

impl PgJournalRecords {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl PersonalRecords for PgJournalRecords {
    async fn gather(&self, person: &Person) -> Result<Records, RepositoryError> {
        let Json(records): Json<Records> = sqlx::query_scalar(
            r"SELECT jsonb_build_object(
                'journal', (SELECT coalesce(jsonb_agg(jsonb_build_object('at', occurred_at, 'action', action, 'about', label,
                        'by_you', actor_id IS NOT DISTINCT FROM $1) ORDER BY occurred_at), '[]')
                    FROM audit_entries
                    WHERE actor_id = $1 OR strpos(label, $2) > 0 OR strpos(label, $3) > 0))",
        )
        .bind(person.account)
        .bind(&person.email)
        .bind(person.full_name())
        .fetch_one(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(records)
    }

    /// The lines stay, for the owner to know what happened: the name and the
    /// address go off them.
    async fn erase(&self, person: &Person) -> Result<(), RepositoryError> {
        sqlx::query(
            "UPDATE audit_entries SET label = replace(replace(label, $1, '…'), $2, '…') \
             WHERE strpos(label, $1) > 0 OR strpos(label, $2) > 0",
        )
        .bind(&person.email)
        .bind(person.full_name())
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(())
    }
}
