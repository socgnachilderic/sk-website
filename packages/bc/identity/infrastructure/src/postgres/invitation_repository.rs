use chrono::{DateTime, Utc};
use identity_domain::InvitationRepository;
use identity_domain::invitation::{Invitation, InvitationId, InvitationRecord};
use identity_domain::value_objects::AccountId;
use sk_kernel::RepositoryError;
use sqlx::PgPool;
use uuid::Uuid;

/// Builds a static `SELECT` on `invitations`, completed by the given clause.
macro_rules! select_invitations {
    ($clause:literal) => {
        concat!(
            "SELECT invitation_id, account_id, resource_id, label, company, created_at, ",
            "expires_at, opened_at, revoked_at FROM invitations ",
            $clause,
            " ORDER BY created_at DESC, invitation_id",
        )
    };
}

/// [`InvitationRepository`] backed by the `invitations` table.
#[derive(Debug, Clone)]
pub struct PgInvitationRepository {
    pool: PgPool,
}

impl PgInvitationRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    async fn fetch(
        &self,
        query: sqlx::query::QueryAs<'_, sqlx::Postgres, InvitationRow, sqlx::postgres::PgArguments>,
    ) -> Result<Vec<Invitation>, RepositoryError> {
        Ok(query
            .fetch_all(&self.pool)
            .await
            .map_err(RepositoryError::storage)?
            .into_iter()
            .map(Invitation::from)
            .collect())
    }
}

#[derive(Debug, sqlx::FromRow)]
struct InvitationRow {
    invitation_id: Uuid,
    account_id: Uuid,
    resource_id: Uuid,
    label: String,
    company: Option<String>,
    created_at: DateTime<Utc>,
    expires_at: DateTime<Utc>,
    opened_at: Option<DateTime<Utc>>,
    revoked_at: Option<DateTime<Utc>>,
}

impl From<InvitationRow> for Invitation {
    fn from(row: InvitationRow) -> Self {
        Self::restore(InvitationRecord {
            id: InvitationId::from_uuid(row.invitation_id),
            account: AccountId::from_uuid(row.account_id),
            resource: row.resource_id,
            label: row.label,
            company: row.company,
            created_at: row.created_at,
            expires_at: row.expires_at,
            opened_at: row.opened_at,
            revoked_at: row.revoked_at,
        })
    }
}

impl InvitationRepository for PgInvitationRepository {
    async fn save(&self, invitation: &Invitation) -> Result<(), RepositoryError> {
        sqlx::query(
            "INSERT INTO invitations (invitation_id, account_id, resource_id, label, company, \
             created_at, expires_at, opened_at, revoked_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) \
             ON CONFLICT (invitation_id) DO UPDATE \
             SET expires_at = $7, opened_at = $8, revoked_at = $9",
        )
        .bind(invitation.id().as_uuid())
        .bind(invitation.account().as_uuid())
        .bind(invitation.resource())
        .bind(invitation.label())
        .bind(invitation.company())
        .bind(invitation.created_at())
        .bind(invitation.expires_at())
        .bind(invitation.opened_at())
        .bind(invitation.revoked_at())
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn find(&self, id: InvitationId) -> Result<Option<Invitation>, RepositoryError> {
        Ok(self
            .fetch(
                sqlx::query_as(select_invitations!("WHERE invitation_id = $1")).bind(id.as_uuid()),
            )
            .await?
            .pop())
    }

    async fn of_account_to(
        &self,
        account: AccountId,
        resource: Uuid,
    ) -> Result<Vec<Invitation>, RepositoryError> {
        self.fetch(
            sqlx::query_as(select_invitations!(
                "WHERE account_id = $1 AND resource_id = $2"
            ))
            .bind(account.as_uuid())
            .bind(resource),
        )
        .await
    }

    async fn of_account(&self, account: AccountId) -> Result<Vec<Invitation>, RepositoryError> {
        self.fetch(
            sqlx::query_as(select_invitations!("WHERE account_id = $1")).bind(account.as_uuid()),
        )
        .await
    }

    async fn all(&self) -> Result<Vec<Invitation>, RepositoryError> {
        self.fetch(sqlx::query_as(select_invitations!(""))).await
    }
}
