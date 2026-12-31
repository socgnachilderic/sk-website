use chrono::{DateTime, Utc};
use client_domain::{FollowingRepository, NewsTopic, ProjectId};
use sk_kernel::RepositoryError;
use sqlx::PgPool;
use uuid::Uuid;

/// [`FollowingRepository`] backed by the `client_project_followers` and
/// `client_news_refused` tables.
#[derive(Debug, Clone)]
pub struct PgFollowingRepository {
    pool: PgPool,
}

impl PgFollowingRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    async fn mark(
        &self,
        statement: &'static str,
        project: ProjectId,
        account: Uuid,
        until: DateTime<Utc>,
    ) -> Result<(), RepositoryError> {
        sqlx::query(statement)
            .bind(project.as_uuid())
            .bind(account)
            .bind(until)
            .execute(&self.pool)
            .await
            .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn marked(
        &self,
        query: &'static str,
        project: ProjectId,
        account: Uuid,
    ) -> Result<Option<DateTime<Utc>>, RepositoryError> {
        let until = sqlx::query_scalar::<_, Option<DateTime<Utc>>>(query)
            .bind(project.as_uuid())
            .bind(account)
            .fetch_optional(&self.pool)
            .await
            .map_err(RepositoryError::storage)?;
        Ok(until.flatten())
    }
}

impl FollowingRepository for PgFollowingRepository {
    async fn read_until(
        &self,
        project: ProjectId,
        account: Uuid,
    ) -> Result<Option<DateTime<Utc>>, RepositoryError> {
        self.marked(
            "SELECT read_until FROM client_project_followers \
             WHERE project_id = $1 AND account_id = $2",
            project,
            account,
        )
        .await
    }

    async fn mark_read(
        &self,
        project: ProjectId,
        account: Uuid,
        until: DateTime<Utc>,
    ) -> Result<(), RepositoryError> {
        self.mark(
            "INSERT INTO client_project_followers AS f (project_id, account_id, read_until) \
             VALUES ($1, $2, $3) ON CONFLICT (project_id, account_id) \
             DO UPDATE SET read_until = greatest(f.read_until, $3)",
            project,
            account,
            until,
        )
        .await
    }

    async fn told_until(
        &self,
        project: ProjectId,
        account: Uuid,
    ) -> Result<Option<DateTime<Utc>>, RepositoryError> {
        self.marked(
            "SELECT told_until FROM client_project_followers \
             WHERE project_id = $1 AND account_id = $2",
            project,
            account,
        )
        .await
    }

    async fn mark_told(
        &self,
        project: ProjectId,
        account: Uuid,
        until: DateTime<Utc>,
    ) -> Result<(), RepositoryError> {
        self.mark(
            "INSERT INTO client_project_followers AS f (project_id, account_id, told_until) \
             VALUES ($1, $2, $3) ON CONFLICT (project_id, account_id) \
             DO UPDATE SET told_until = greatest(f.told_until, $3)",
            project,
            account,
            until,
        )
        .await
    }

    async fn wanted(&self, account: Uuid) -> Result<Vec<NewsTopic>, RepositoryError> {
        let refused = sqlx::query_scalar::<_, String>(
            "SELECT topic FROM client_news_refused WHERE account_id = $1",
        )
        .bind(account)
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(NewsTopic::ALL
            .into_iter()
            .filter(|topic| refused.iter().all(|refused| refused != topic.code()))
            .collect())
    }

    async fn choose(&self, account: Uuid, wanted: &[NewsTopic]) -> Result<(), RepositoryError> {
        let refused: Vec<_> = NewsTopic::ALL
            .into_iter()
            .filter(|topic| !wanted.contains(topic))
            .map(|topic| topic.code().to_owned())
            .collect();
        let mut transaction = self.pool.begin().await.map_err(RepositoryError::storage)?;
        sqlx::query("DELETE FROM client_news_refused WHERE account_id = $1")
            .bind(account)
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;
        sqlx::query(
            "INSERT INTO client_news_refused (account_id, topic) SELECT $1, unnest($2::text[])",
        )
        .bind(account)
        .bind(refused)
        .execute(&mut *transaction)
        .await
        .map_err(RepositoryError::storage)?;
        transaction.commit().await.map_err(RepositoryError::storage)
    }
}
