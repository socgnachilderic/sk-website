use chrono::{DateTime, Utc};
use identity_domain::access::{ProviderUser, SecretHash, SignUp, SignUpRepository};
use identity_domain::value_objects::Email;
use sk_kernel::{Language, RepositoryError};
use sqlx::PgPool;

/// [`SignUpRepository`] backed by the `sign_ups` table.
#[derive(Debug, Clone)]
pub struct PgSignUpRepository {
    pool: PgPool,
}

impl PgSignUpRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(Debug, sqlx::FromRow)]
struct SignUpRow {
    token_hash: Vec<u8>,
    email: String,
    first_name: Option<String>,
    last_name: Option<String>,
    provider: Option<String>,
    subject: Option<String>,
    username: Option<String>,
    language: String,
    expires_at: DateTime<Utc>,
    used_at: Option<DateTime<Utc>>,
}

fn corrupted(error: &dyn std::fmt::Display) -> RepositoryError {
    RepositoryError::CorruptedRecord(format!("sign-up: {error}"))
}

impl TryFrom<SignUpRow> for SignUp {
    type Error = RepositoryError;

    fn try_from(row: SignUpRow) -> Result<Self, Self::Error> {
        Ok(Self {
            hash: SecretHash::from_bytes(&row.token_hash).map_err(|error| corrupted(&error))?,
            email: Email::parse(&row.email).map_err(|error| corrupted(&error))?,
            first_name: row.first_name,
            last_name: row.last_name,
            provider: match (row.provider, row.subject, row.username) {
                (Some(provider), Some(subject), Some(username)) => Some(ProviderUser {
                    provider,
                    subject,
                    username,
                }),
                _ => None,
            },
            language: row
                .language
                .parse::<Language>()
                .map_err(|error| corrupted(&error))?,
            expires_at: row.expires_at,
            used_at: row.used_at,
        })
    }
}

impl SignUpRepository for PgSignUpRepository {
    async fn insert(&self, sign_up: &SignUp) -> Result<(), RepositoryError> {
        let provider = sign_up.provider.as_ref();
        sqlx::query(
            "INSERT INTO sign_ups (token_hash, email, first_name, last_name, provider, subject, \
             username, language, expires_at, used_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(sign_up.hash.as_bytes())
        .bind(sign_up.email.as_str())
        .bind(&sign_up.first_name)
        .bind(&sign_up.last_name)
        .bind(provider.map(|user| &user.provider))
        .bind(provider.map(|user| &user.subject))
        .bind(provider.map(|user| &user.username))
        .bind(sign_up.language.code())
        .bind(sign_up.expires_at)
        .bind(sign_up.used_at)
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn find(&self, hash: SecretHash) -> Result<Option<SignUp>, RepositoryError> {
        sqlx::query_as::<_, SignUpRow>(
            "SELECT token_hash, email, first_name, last_name, provider, subject, username, \
             language, expires_at, used_at FROM sign_ups WHERE token_hash = $1",
        )
        .bind(hash.as_bytes())
        .fetch_optional(&self.pool)
        .await
        .map_err(RepositoryError::storage)?
        .map(SignUp::try_from)
        .transpose()
    }

    async fn finish(&self, hash: SecretHash, at: DateTime<Utc>) -> Result<bool, RepositoryError> {
        let finished = sqlx::query(
            "UPDATE sign_ups SET used_at = $2 WHERE token_hash = $1 AND used_at IS NULL",
        )
        .bind(hash.as_bytes())
        .bind(at)
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(finished.rows_affected() == 1)
    }

    async fn count(&self, email: &Email, since: DateTime<Utc>) -> Result<usize, RepositoryError> {
        let count: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM sign_ups \
             WHERE email = $1 AND created_at >= $2 AND provider IS NULL",
        )
        .bind(email.as_str())
        .bind(since)
        .fetch_one(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        usize::try_from(count).map_err(RepositoryError::storage)
    }

    async fn erase_expired(&self, before: DateTime<Utc>) -> Result<u64, RepositoryError> {
        let erased = sqlx::query("DELETE FROM sign_ups WHERE expires_at < $1")
            .bind(before)
            .execute(&self.pool)
            .await
            .map_err(RepositoryError::storage)?;
        Ok(erased.rows_affected())
    }
}
