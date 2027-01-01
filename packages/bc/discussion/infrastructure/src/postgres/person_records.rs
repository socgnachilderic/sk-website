use sk_kernel::{Person, PersonalRecords, Records, RepositoryError};
use sqlx::PgPool;
use sqlx::types::Json;

/// The discussions' share of what the site keeps about a person: what they
/// wrote and reported, and how they stand.
#[derive(Debug, Clone)]
pub struct PgDiscussionRecords {
    pool: PgPool,
}

impl PgDiscussionRecords {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl PersonalRecords for PgDiscussionRecords {
    async fn gather(&self, person: &Person) -> Result<Records, RepositoryError> {
        let Json(records): Json<Records> = sqlx::query_scalar(
            r"SELECT jsonb_build_object(
                'comments', (SELECT coalesce(jsonb_agg(jsonb_build_object('written_at', written_at, 'edited_at', edited_at,
                        'name', author_name, 'state', state, 'text', text) ORDER BY written_at), '[]')
                    FROM comments WHERE author_id = $1),
                'comments_reported', (SELECT coalesce(jsonb_agg(jsonb_build_object('reported_at', reported_at, 'reason', reason)
                        ORDER BY reported_at), '[]')
                    FROM comment_reports WHERE reporter_id = $1),
                'commenting', (SELECT jsonb_build_object('trusted_since', trusted_at, 'blocked_since', blocked_at,
                        'refuses_emails', refuses_news)
                    FROM commenters WHERE account_id = $1))",
        )
        .bind(person.account)
        .fetch_one(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(records)
    }

    async fn rename(&self, person: &Person) -> Result<(), RepositoryError> {
        sqlx::query("UPDATE comments SET author_name = $2 WHERE author_id = $1")
            .bind(person.account)
            .bind(&person.shown_name)
            .execute(&self.pool)
            .await
            .map_err(RepositoryError::storage)?;
        Ok(())
    }

    /// Their words go with them: only the places of the comments stay, for
    /// the answers others wrote.
    async fn erase(&self, person: &Person) -> Result<(), RepositoryError> {
        let mut transaction = self.pool.begin().await.map_err(RepositoryError::storage)?;

        for erase in [
            "DELETE FROM comment_reports r USING comments c \
             WHERE r.comment_id = c.comment_id AND c.author_id = $1",
            "UPDATE comment_reports SET reporter_id = NULL WHERE reporter_id = $1",
            "UPDATE comments SET state = 'removed', text = NULL, author_id = NULL, \
                 author_name = NULL WHERE author_id = $1",
            "DELETE FROM commenters WHERE account_id = $1",
        ] {
            sqlx::query(erase)
                .bind(person.account)
                .execute(&mut *transaction)
                .await
                .map_err(RepositoryError::storage)?;
        }

        transaction.commit().await.map_err(RepositoryError::storage)
    }
}
