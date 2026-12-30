use chrono::{DateTime, Utc};
use identity_domain::access::{
    AccessRepository, Channel, LinkPurpose, LoginLink, OneTimeCode, Passkey, PasskeyId,
    PasskeyName, PasswordDigest, ProviderLink, SecretHash, Session, StoredCredential,
};
use identity_domain::value_objects::AccountId;
use sk_kernel::RepositoryError;
use sqlx::PgPool;
use uuid::Uuid;

/// [`AccessRepository`] backed by the `provider_links`, `passwords`,
/// `one_time_codes`, `passkeys`, `recovery_codes`, `login_links` and
/// `sessions` tables.
#[derive(Debug, Clone)]
pub struct PgAccessRepository {
    pool: PgPool,
}

impl PgAccessRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(Debug, sqlx::FromRow)]
struct PasskeyRow {
    passkey_id: Uuid,
    account_id: Uuid,
    credential_id: Vec<u8>,
    name: String,
    credential: String,
    created_at: DateTime<Utc>,
    last_used_at: Option<DateTime<Utc>>,
}

impl TryFrom<PasskeyRow> for Passkey {
    type Error = RepositoryError;

    fn try_from(row: PasskeyRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: PasskeyId::from_uuid(row.passkey_id),
            account: AccountId::from_uuid(row.account_id),
            credential_id: row.credential_id,
            name: PasskeyName::new(&row.name)
                .map_err(|error| corrupted("passkey", row.passkey_id, &error))?,
            credential: StoredCredential(row.credential),
            created_at: row.created_at,
            last_used_at: row.last_used_at,
        })
    }
}

#[derive(Debug, sqlx::FromRow)]
struct LoginLinkRow {
    token_hash: Vec<u8>,
    account_id: Uuid,
    purpose: String,
    target: Option<Uuid>,
    expires_at: DateTime<Utc>,
    used_at: Option<DateTime<Utc>>,
}

impl TryFrom<LoginLinkRow> for LoginLink {
    type Error = RepositoryError;

    fn try_from(row: LoginLinkRow) -> Result<Self, Self::Error> {
        let account = row.account_id;
        let purpose = LinkPurpose::from_code(&row.purpose).ok_or_else(|| {
            corrupted(
                "login link of account",
                account,
                &format!("unknown purpose `{}`", row.purpose),
            )
        })?;
        Ok(Self::restore(
            hash(&row.token_hash, "login link of account", account)?,
            AccountId::from_uuid(account),
            purpose,
            row.target,
            row.expires_at,
            row.used_at,
        ))
    }
}

#[derive(Debug, sqlx::FromRow)]
struct OneTimeCodeRow {
    code_id: Uuid,
    account_id: Uuid,
    channel: String,
    code_hash: Vec<u8>,
    created_at: DateTime<Utc>,
    attempts: i16,
    used_at: Option<DateTime<Utc>>,
}

impl TryFrom<OneTimeCodeRow> for OneTimeCode {
    type Error = RepositoryError;

    fn try_from(row: OneTimeCodeRow) -> Result<Self, Self::Error> {
        let id = row.code_id;
        let channel = Channel::from_code(&row.channel).ok_or_else(|| {
            corrupted(
                "one-time code",
                id,
                &format!("unknown channel `{}`", row.channel),
            )
        })?;
        let attempts =
            u8::try_from(row.attempts).map_err(|error| corrupted("one-time code", id, &error))?;
        Ok(Self::restore(
            id,
            AccountId::from_uuid(row.account_id),
            channel,
            hash(&row.code_hash, "one-time code", id)?,
            row.created_at,
            attempts,
            row.used_at,
        ))
    }
}

#[derive(Debug, sqlx::FromRow)]
struct SessionRow {
    token_hash: Vec<u8>,
    account_id: Uuid,
    created_at: DateTime<Utc>,
    expires_at: DateTime<Utc>,
}

impl TryFrom<SessionRow> for Session {
    type Error = RepositoryError;

    fn try_from(row: SessionRow) -> Result<Self, Self::Error> {
        Ok(Self::restore(
            hash(&row.token_hash, "session of account", row.account_id)?,
            AccountId::from_uuid(row.account_id),
            row.created_at,
            row.expires_at,
        ))
    }
}

fn corrupted(what: &str, id: Uuid, error: &dyn std::fmt::Display) -> RepositoryError {
    RepositoryError::CorruptedRecord(format!("{what} {id}: {error}"))
}

fn hash(bytes: &[u8], what: &str, id: Uuid) -> Result<SecretHash, RepositoryError> {
    SecretHash::from_bytes(bytes).map_err(|error| corrupted(what, id, &error))
}

#[derive(Debug, sqlx::FromRow)]
struct ProviderLinkRow {
    account_id: Uuid,
    provider: String,
    subject: String,
    username: String,
}

impl TryFrom<ProviderLinkRow> for ProviderLink {
    type Error = RepositoryError;

    fn try_from(row: ProviderLinkRow) -> Result<Self, Self::Error> {
        ProviderLink::new(
            AccountId::from_uuid(row.account_id),
            &row.provider,
            &row.subject,
            &row.username,
        )
        .map_err(|error| corrupted("provider link of account", row.account_id, &error))
    }
}

impl AccessRepository for PgAccessRepository {
    async fn provider_link(
        &self,
        account: AccountId,
        provider: &str,
    ) -> Result<Option<ProviderLink>, RepositoryError> {
        sqlx::query_as::<_, ProviderLinkRow>(
            "SELECT account_id, provider, subject, username FROM provider_links \
             WHERE account_id = $1 AND provider = $2",
        )
        .bind(account.as_uuid())
        .bind(provider)
        .fetch_optional(&self.pool)
        .await
        .map_err(RepositoryError::storage)?
        .map(ProviderLink::try_from)
        .transpose()
    }

    async fn account_linked_to(
        &self,
        provider: &str,
        subject: &str,
    ) -> Result<Option<AccountId>, RepositoryError> {
        let account: Option<Uuid> = sqlx::query_scalar(
            "SELECT account_id FROM provider_links WHERE provider = $1 AND subject = $2",
        )
        .bind(provider)
        .bind(subject)
        .fetch_optional(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(account.map(AccountId::from_uuid))
    }

    async fn save_provider_link(
        &self,
        link: &ProviderLink,
        at: DateTime<Utc>,
    ) -> Result<(), RepositoryError> {
        sqlx::query(
            "INSERT INTO provider_links (account_id, provider, subject, username, linked_at) \
             VALUES ($1, $2, $3, $4, $5) \
             ON CONFLICT (account_id, provider) \
             DO UPDATE SET subject = EXCLUDED.subject, username = EXCLUDED.username",
        )
        .bind(link.account().as_uuid())
        .bind(link.provider())
        .bind(link.subject())
        .bind(link.username())
        .bind(at)
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn password_of(
        &self,
        account: AccountId,
    ) -> Result<Option<PasswordDigest>, RepositoryError> {
        let digest: Option<String> =
            sqlx::query_scalar("SELECT password_hash FROM passwords WHERE account_id = $1")
                .bind(account.as_uuid())
                .fetch_optional(&self.pool)
                .await
                .map_err(RepositoryError::storage)?;
        Ok(digest.map(PasswordDigest::restore))
    }

    async fn set_password(
        &self,
        account: AccountId,
        digest: &PasswordDigest,
        at: DateTime<Utc>,
    ) -> Result<(), RepositoryError> {
        sqlx::query(
            "INSERT INTO passwords (account_id, password_hash, updated_at) VALUES ($1, $2, $3) \
             ON CONFLICT (account_id) \
             DO UPDATE SET password_hash = EXCLUDED.password_hash, updated_at = EXCLUDED.updated_at",
        )
        .bind(account.as_uuid())
        .bind(digest.as_str())
        .bind(at)
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn replace_one_time_code(&self, code: &OneTimeCode) -> Result<(), RepositoryError> {
        sqlx::query(
            "INSERT INTO one_time_codes \
             (code_id, account_id, channel, code_hash, created_at, attempts, used_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7) \
             ON CONFLICT (account_id) DO UPDATE SET code_id = EXCLUDED.code_id, \
             channel = EXCLUDED.channel, code_hash = EXCLUDED.code_hash, \
             created_at = EXCLUDED.created_at, attempts = EXCLUDED.attempts, \
             used_at = EXCLUDED.used_at",
        )
        .bind(code.id())
        .bind(code.account().as_uuid())
        .bind(code.channel().code())
        .bind(code.hash().as_bytes())
        .bind(code.created_at())
        .bind(i16::from(code.attempts()))
        .bind(code.used_at())
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn latest_one_time_code(
        &self,
        account: AccountId,
    ) -> Result<Option<OneTimeCode>, RepositoryError> {
        sqlx::query_as::<_, OneTimeCodeRow>(
            "SELECT code_id, account_id, channel, code_hash, created_at, attempts, used_at \
             FROM one_time_codes WHERE account_id = $1",
        )
        .bind(account.as_uuid())
        .fetch_optional(&self.pool)
        .await
        .map_err(RepositoryError::storage)?
        .map(OneTimeCode::try_from)
        .transpose()
    }

    async fn count_code_attempt(&self, code: Uuid) -> Result<(), RepositoryError> {
        sqlx::query("UPDATE one_time_codes SET attempts = attempts + 1 WHERE code_id = $1")
            .bind(code)
            .execute(&self.pool)
            .await
            .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn use_one_time_code(
        &self,
        code: Uuid,
        at: DateTime<Utc>,
    ) -> Result<bool, RepositoryError> {
        let used = sqlx::query(
            "UPDATE one_time_codes SET used_at = $2 WHERE code_id = $1 AND used_at IS NULL",
        )
        .bind(code)
        .bind(at)
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(used.rows_affected() == 1)
    }

    async fn insert_passkey(&self, passkey: &Passkey) -> Result<(), RepositoryError> {
        sqlx::query(
            "INSERT INTO passkeys (passkey_id, account_id, credential_id, name, credential, \
             created_at, last_used_at) VALUES ($1, $2, $3, $4, $5::jsonb, $6, $7)",
        )
        .bind(passkey.id.as_uuid())
        .bind(passkey.account.as_uuid())
        .bind(&passkey.credential_id)
        .bind(passkey.name.as_str())
        .bind(&passkey.credential.0)
        .bind(passkey.created_at)
        .bind(passkey.last_used_at)
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn remove_passkey(
        &self,
        account: AccountId,
        passkey: PasskeyId,
    ) -> Result<bool, RepositoryError> {
        let removed = sqlx::query("DELETE FROM passkeys WHERE account_id = $1 AND passkey_id = $2")
            .bind(account.as_uuid())
            .bind(passkey.as_uuid())
            .execute(&self.pool)
            .await
            .map_err(RepositoryError::storage)?;
        Ok(removed.rows_affected() == 1)
    }

    async fn passkeys_of(&self, account: AccountId) -> Result<Vec<Passkey>, RepositoryError> {
        sqlx::query_as::<_, PasskeyRow>(
            "SELECT passkey_id, account_id, credential_id, name, credential::text AS credential, \
             created_at, last_used_at FROM passkeys WHERE account_id = $1 ORDER BY created_at",
        )
        .bind(account.as_uuid())
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?
        .into_iter()
        .map(Passkey::try_from)
        .collect()
    }

    async fn passkey_used(
        &self,
        passkey: PasskeyId,
        credential: Option<&StoredCredential>,
        at: DateTime<Utc>,
    ) -> Result<(), RepositoryError> {
        sqlx::query(
            "UPDATE passkeys SET last_used_at = $2, \
             credential = COALESCE($3::jsonb, credential) WHERE passkey_id = $1",
        )
        .bind(passkey.as_uuid())
        .bind(at)
        .bind(credential.map(|credential| credential.0.as_str()))
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn replace_recovery_codes(
        &self,
        account: AccountId,
        hashes: &[SecretHash],
        at: DateTime<Utc>,
    ) -> Result<(), RepositoryError> {
        let mut transaction = self.pool.begin().await.map_err(RepositoryError::storage)?;
        sqlx::query("DELETE FROM recovery_codes WHERE account_id = $1")
            .bind(account.as_uuid())
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;

        for hash in hashes {
            sqlx::query(
                "INSERT INTO recovery_codes (code_hash, account_id, created_at) VALUES ($1, $2, $3)",
            )
            .bind(hash.as_bytes())
            .bind(account.as_uuid())
            .bind(at)
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;
        }

        transaction.commit().await.map_err(RepositoryError::storage)
    }

    async fn use_recovery_code(
        &self,
        hash: SecretHash,
        at: DateTime<Utc>,
    ) -> Result<Option<AccountId>, RepositoryError> {
        let account: Option<Uuid> = sqlx::query_scalar(
            "UPDATE recovery_codes SET used_at = $2 \
             WHERE code_hash = $1 AND used_at IS NULL RETURNING account_id",
        )
        .bind(hash.as_bytes())
        .bind(at)
        .fetch_optional(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(account.map(AccountId::from_uuid))
    }

    async fn unused_recovery_codes(&self, account: AccountId) -> Result<usize, RepositoryError> {
        let count: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM recovery_codes WHERE account_id = $1 AND used_at IS NULL",
        )
        .bind(account.as_uuid())
        .fetch_one(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        usize::try_from(count).map_err(RepositoryError::storage)
    }

    async fn insert_login_link(&self, link: &LoginLink) -> Result<(), RepositoryError> {
        sqlx::query(
            "INSERT INTO login_links (token_hash, account_id, purpose, target, expires_at, used_at) \
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(link.hash().as_bytes())
        .bind(link.account().as_uuid())
        .bind(link.purpose().code())
        .bind(link.target())
        .bind(link.expires_at())
        .bind(link.used_at())
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn count_login_links(
        &self,
        account: AccountId,
        purpose: LinkPurpose,
        since: DateTime<Utc>,
    ) -> Result<usize, RepositoryError> {
        let count: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM login_links \
             WHERE account_id = $1 AND purpose = $2 AND created_at >= $3",
        )
        .bind(account.as_uuid())
        .bind(purpose.code())
        .bind(since)
        .fetch_one(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        usize::try_from(count).map_err(RepositoryError::storage)
    }

    async fn find_login_link(
        &self,
        hash: SecretHash,
    ) -> Result<Option<LoginLink>, RepositoryError> {
        sqlx::query_as::<_, LoginLinkRow>(
            "SELECT token_hash, account_id, purpose, target, expires_at, used_at \
             FROM login_links WHERE token_hash = $1",
        )
        .bind(hash.as_bytes())
        .fetch_optional(&self.pool)
        .await
        .map_err(RepositoryError::storage)?
        .map(LoginLink::try_from)
        .transpose()
    }

    async fn use_login_link(
        &self,
        hash: SecretHash,
        at: DateTime<Utc>,
    ) -> Result<bool, RepositoryError> {
        let updated = sqlx::query(
            "UPDATE login_links SET used_at = $2 WHERE token_hash = $1 AND used_at IS NULL",
        )
        .bind(hash.as_bytes())
        .bind(at)
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(updated.rows_affected() == 1)
    }

    async fn insert_session(&self, session: &Session) -> Result<(), RepositoryError> {
        // Expired sessions are swept as new ones open: no separate job.
        sqlx::query("DELETE FROM sessions WHERE expires_at < now()")
            .execute(&self.pool)
            .await
            .map_err(RepositoryError::storage)?;
        sqlx::query(
            "INSERT INTO sessions (token_hash, account_id, created_at, expires_at) \
             VALUES ($1, $2, $3, $4)",
        )
        .bind(session.hash().as_bytes())
        .bind(session.account().as_uuid())
        .bind(session.created_at())
        .bind(session.expires_at())
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn find_session(&self, hash: SecretHash) -> Result<Option<Session>, RepositoryError> {
        sqlx::query_as::<_, SessionRow>(
            "SELECT token_hash, account_id, created_at, expires_at FROM sessions WHERE token_hash = $1",
        )
        .bind(hash.as_bytes())
        .fetch_optional(&self.pool)
        .await
        .map_err(RepositoryError::storage)?
        .map(Session::try_from)
        .transpose()
    }

    async fn delete_session(&self, hash: SecretHash) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM sessions WHERE token_hash = $1")
            .bind(hash.as_bytes())
            .execute(&self.pool)
            .await
            .map_err(RepositoryError::storage)?;
        Ok(())
    }
}
