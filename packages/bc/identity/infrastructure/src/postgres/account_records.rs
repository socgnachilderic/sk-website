use sk_kernel::{Person, PersonalRecords, Records, RepositoryError};
use sqlx::PgPool;
use sqlx::types::Json;

/// The account's own share of what the site keeps about a person: who they
/// are, what signs them in, what they were invited to. Erased last: the
/// other shares are found by the account.
#[derive(Debug, Clone)]
pub struct PgAccountRecords {
    pool: PgPool,
}

impl PgAccountRecords {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl PersonalRecords for PgAccountRecords {
    async fn gather(&self, person: &Person) -> Result<Records, RepositoryError> {
        let Json(records): Json<Records> = sqlx::query_scalar(
            r"SELECT jsonb_build_object(
                'account', (SELECT jsonb_build_object(
                        'first_name', first_name, 'last_name', last_name,
                        'display_name', display_name, 'email', email, 'phone_number', phone_number,
                        'job_title', jobs, 'birthdate', birthdate, 'country', country, 'city', city,
                        'language', language, 'created_at', created_at,
                        'has_password', EXISTS (SELECT 1 FROM passwords p WHERE p.account_id = $1),
                        'roles', ARRAY(SELECT grant_name FROM account_grants g
                                       WHERE g.account_id = $1 ORDER BY grant_name))
                    FROM accounts WHERE account_id = $1),
                'passkeys', (SELECT coalesce(jsonb_agg(jsonb_build_object('name', name, 'created_at', created_at, 'last_used_at', last_used_at) ORDER BY created_at), '[]')
                    FROM passkeys WHERE account_id = $1),
                'sessions', (SELECT coalesce(jsonb_agg(jsonb_build_object('opened_at', created_at, 'expires_at', expires_at) ORDER BY created_at), '[]')
                    FROM sessions WHERE account_id = $1),
                'linked_accounts', (SELECT coalesce(jsonb_agg(jsonb_build_object('provider', provider, 'username', username,
                        'identifier', subject, 'linked_at', linked_at) ORDER BY linked_at), '[]')
                    FROM provider_links WHERE account_id = $1),
                'sign_in_links', (SELECT coalesce(jsonb_agg(jsonb_build_object('sent_at', created_at, 'used_at', used_at) ORDER BY created_at), '[]')
                    FROM login_links WHERE account_id = $1),
                'invitations', (SELECT coalesce(jsonb_agg(jsonb_build_object('to', label, 'company', company, 'sent_at', created_at,
                        'opened_at', opened_at, 'ends_at', expires_at, 'revoked_at', revoked_at) ORDER BY created_at), '[]')
                    FROM invitations WHERE account_id = $1))",
        )
        .bind(person.account)
        .fetch_one(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(records)
    }

    async fn erase(&self, person: &Person) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM sign_ups WHERE email = $1")
            .bind(&person.email)
            .execute(&self.pool)
            .await
            .map_err(RepositoryError::storage)?;
        // What hangs from the account (sessions, passkeys, links,
        // invitations) goes with it. Never the owner's, whoever asks.
        sqlx::query(
            "DELETE FROM accounts WHERE account_id = $1 AND NOT EXISTS ( \
                 SELECT 1 FROM account_grants g WHERE g.account_id = $1 AND g.grant_name = 'owner')",
        )
        .bind(person.account)
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(())
    }
}
