use std::collections::HashMap;

use chrono::{DateTime, Utc};
use client_domain::{
    ContactRequest, Member, Organisation, OrganisationId, OrganisationRepository, Person,
};
use sk_kernel::RepositoryError;
use sqlx::{PgExecutor, PgPool};
use uuid::Uuid;

use super::{corrupted, request_repository};

#[derive(Debug, sqlx::FromRow)]
struct OrganisationRow {
    organisation_id: Uuid,
    name: String,
    created_at: DateTime<Utc>,
}

#[derive(Debug, sqlx::FromRow)]
struct MemberRow {
    organisation_id: Uuid,
    account_id: Uuid,
    first_name: String,
    last_name: String,
    email: String,
    invited_by: Option<Uuid>,
    invited_at: DateTime<Utc>,
}

impl TryFrom<MemberRow> for Member {
    type Error = RepositoryError;

    fn try_from(row: MemberRow) -> Result<Self, RepositoryError> {
        Ok(Self {
            account: row.account_id,
            person: Person::new(&row.first_name, &row.last_name, &row.email)
                .map_err(|error| corrupted(&error))?,
            invited_by: row.invited_by,
            invited_at: row.invited_at,
        })
    }
}

async fn insert_member(
    organisation: OrganisationId,
    member: &Member,
    executor: impl PgExecutor<'_>,
) -> Result<(), RepositoryError> {
    sqlx::query(
        "INSERT INTO organisation_members (organisation_id, account_id, first_name, last_name, \
             email, invited_by, invited_at) VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(organisation.as_uuid())
    .bind(member.account)
    .bind(member.person.first_name())
    .bind(member.person.last_name())
    .bind(member.person.email())
    .bind(member.invited_by)
    .bind(member.invited_at)
    .execute(executor)
    .await
    .map_err(RepositoryError::storage)?;
    Ok(())
}

/// [`OrganisationRepository`] backed by the `organisations` and
/// `organisation_members` tables.
#[derive(Debug, Clone)]
pub struct PgOrganisationRepository {
    pool: PgPool,
}

impl PgOrganisationRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// The organisations of these rows, in their order, with their members.
    async fn whole(
        &self,
        rows: Vec<OrganisationRow>,
    ) -> Result<Vec<Organisation>, RepositoryError> {
        let ids: Vec<Uuid> = rows.iter().map(|row| row.organisation_id).collect();
        let members = sqlx::query_as::<_, MemberRow>(
            "SELECT organisation_id, account_id, first_name, last_name, email, invited_by, \
                    invited_at \
             FROM organisation_members WHERE organisation_id = ANY($1) \
             ORDER BY invited_at, last_name, first_name",
        )
        .bind(ids)
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        let mut teams = HashMap::<Uuid, Vec<Member>>::new();

        for row in members {
            teams
                .entry(row.organisation_id)
                .or_default()
                .push(Member::try_from(row)?);
        }

        rows.into_iter()
            .map(|row| {
                Organisation::restore(
                    OrganisationId::from_uuid(row.organisation_id),
                    &row.name,
                    row.created_at,
                    teams.remove(&row.organisation_id).unwrap_or_default(),
                )
                .map_err(|error| corrupted(&error))
            })
            .collect()
    }
}

impl OrganisationRepository for PgOrganisationRepository {
    async fn open_for(
        &self,
        organisation: &Organisation,
        request: &ContactRequest,
    ) -> Result<(), RepositoryError> {
        let mut transaction = self.pool.begin().await.map_err(RepositoryError::storage)?;
        sqlx::query(
            "INSERT INTO organisations (organisation_id, name, created_at) VALUES ($1, $2, $3)",
        )
        .bind(organisation.id().as_uuid())
        .bind(organisation.name())
        .bind(organisation.created_at())
        .execute(&mut *transaction)
        .await
        .map_err(RepositoryError::storage)?;

        for member in organisation.members() {
            insert_member(organisation.id(), member, &mut *transaction).await?;
        }

        request_repository::write(request, &mut *transaction).await?;
        transaction.commit().await.map_err(RepositoryError::storage)
    }

    async fn add_member(
        &self,
        organisation: OrganisationId,
        member: &Member,
    ) -> Result<(), RepositoryError> {
        insert_member(organisation, member, &self.pool).await
    }

    async fn remove_member(
        &self,
        organisation: OrganisationId,
        account: Uuid,
    ) -> Result<(), RepositoryError> {
        sqlx::query(
            "DELETE FROM organisation_members WHERE organisation_id = $1 AND account_id = $2",
        )
        .bind(organisation.as_uuid())
        .bind(account)
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn find(&self, id: OrganisationId) -> Result<Option<Organisation>, RepositoryError> {
        let rows = sqlx::query_as::<_, OrganisationRow>(
            "SELECT organisation_id, name, created_at FROM organisations \
             WHERE organisation_id = $1",
        )
        .bind(id.as_uuid())
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(self.whole(rows).await?.pop())
    }

    async fn of_account(&self, account: Uuid) -> Result<Vec<Organisation>, RepositoryError> {
        let rows = sqlx::query_as::<_, OrganisationRow>(
            "SELECT organisation_id, name, created_at FROM organisations \
             JOIN organisation_members USING (organisation_id) \
             WHERE account_id = $1 ORDER BY lower(name), organisation_id",
        )
        .bind(account)
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        self.whole(rows).await
    }

    async fn all(&self) -> Result<Vec<Organisation>, RepositoryError> {
        let rows = sqlx::query_as::<_, OrganisationRow>(
            "SELECT organisation_id, name, created_at FROM organisations \
             ORDER BY lower(name), organisation_id",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        self.whole(rows).await
    }
}
