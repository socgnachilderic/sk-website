use identity_domain::value_objects::Email;
use identity_domain::{User, UserRepository};
use sk_kernel::RepositoryError;
use sqlx::PgPool;

use super::user_row::UserRow;

/// Builds a static `SELECT` on `users`, completed by the given clause.
macro_rules! select_users {
    ($clause:literal) => {
        concat!(
            "SELECT user_id, first_name, last_name, jobs, birthdate, email, phone_number, ",
            "country, city, is_superuser FROM users ",
            $clause,
        )
    };
}

/// [`UserRepository`] backed by the `users` table.
#[derive(Debug, Clone)]
pub struct PgUserRepository {
    pool: PgPool,
}

impl PgUserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl UserRepository for PgUserRepository {
    async fn insert(&self, user: &User) -> Result<(), RepositoryError> {
        let profile = user.profile();
        sqlx::query(
            "INSERT INTO users (user_id, first_name, last_name, email, phone_number, jobs, \
             birthdate, country, city, is_superuser) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(user.id().as_uuid())
        .bind(profile.name.first_name())
        .bind(profile.name.last_name())
        .bind(profile.email.as_str())
        .bind(profile.phone_number.to_string())
        .bind(profile.job_title.as_str())
        .bind(profile.birthdate.date())
        .bind(profile.location.country())
        .bind(profile.location.city())
        .bind(user.is_superuser())
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;

        Ok(())
    }

    async fn find_superuser(&self) -> Result<Option<User>, RepositoryError> {
        sqlx::query_as::<_, UserRow>(select_users!("WHERE is_superuser LIMIT 1"))
            .fetch_optional(&self.pool)
            .await
            .map_err(RepositoryError::storage)?
            .map(User::try_from)
            .transpose()
    }

    async fn find_by_email(&self, email: &Email) -> Result<Option<User>, RepositoryError> {
        sqlx::query_as::<_, UserRow>(select_users!("WHERE email = $1"))
            .bind(email.as_str())
            .fetch_optional(&self.pool)
            .await
            .map_err(RepositoryError::storage)?
            .map(User::try_from)
            .transpose()
    }
}
