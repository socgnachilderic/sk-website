use chrono::{DateTime, Utc};
use client_domain::{
    ContactRequest, ContactRequestRecord, ContactRequestRepository, Need, OrganisationId, Person,
    RequestId, RequestState,
};
use sk_kernel::RepositoryError;
use sqlx::{PgExecutor, PgPool};
use uuid::Uuid;

use super::corrupted;

#[derive(Debug, sqlx::FromRow)]
struct RequestRow {
    request_id: Uuid,
    first_name: String,
    last_name: String,
    email: String,
    company: Option<String>,
    need: String,
    language: String,
    received_at: DateTime<Utc>,
    state: String,
    decided_at: Option<DateTime<Utc>>,
    organisation_id: Option<Uuid>,
}

impl TryFrom<RequestRow> for ContactRequest {
    type Error = RepositoryError;

    fn try_from(row: RequestRow) -> Result<Self, RepositoryError> {
        let state = match (row.state.as_str(), row.decided_at) {
            ("received", None) => RequestState::Received,
            ("accepted", Some(at)) => RequestState::Accepted {
                at,
                organisation: row.organisation_id.map(OrganisationId::from_uuid),
            },
            ("declined", Some(at)) => RequestState::Declined { at },
            (state, _) => {
                return Err(RepositoryError::CorruptedRecord(format!(
                    "contact request in state {state}"
                )));
            }
        };

        Ok(Self::restore(ContactRequestRecord {
            id: RequestId::from_uuid(row.request_id),
            person: Person::new(&row.first_name, &row.last_name, &row.email)
                .map_err(|error| corrupted(&error))?,
            company: row.company,
            need: Need::new(&row.need).map_err(|error| corrupted(&error))?,
            language: row.language.parse().map_err(|_| {
                RepositoryError::CorruptedRecord(format!("language {}", row.language))
            })?,
            received_at: row.received_at,
            state,
        }))
    }
}

/// Every query reads the same columns: only what follows `FROM` changes.
macro_rules! select_requests {
    ($rest:literal) => {
        concat!(
            "SELECT request_id, first_name, last_name, email, company, need, language, \
                    received_at, state, decided_at, organisation_id \
             FROM contact_requests ",
            $rest
        )
    };
}

/// Keeps a request, replacing it when it is known.
pub(super) async fn write(
    request: &ContactRequest,
    executor: impl PgExecutor<'_>,
) -> Result<(), RepositoryError> {
    let (decided_at, organisation) = match request.state() {
        RequestState::Received => (None, None),
        RequestState::Accepted { at, organisation } => (Some(at), organisation),
        RequestState::Declined { at } => (Some(at), None),
    };

    sqlx::query(
        "INSERT INTO contact_requests (request_id, first_name, last_name, email, company, need, \
             language, received_at, state, decided_at, organisation_id) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11) \
         ON CONFLICT (request_id) DO UPDATE SET state = EXCLUDED.state, \
             decided_at = EXCLUDED.decided_at, organisation_id = EXCLUDED.organisation_id",
    )
    .bind(request.id().as_uuid())
    .bind(request.person().first_name())
    .bind(request.person().last_name())
    .bind(request.person().email())
    .bind(request.company())
    .bind(request.need().as_str())
    .bind(request.language().code())
    .bind(request.received_at())
    .bind(request.state().code())
    .bind(decided_at)
    .bind(organisation.map(OrganisationId::as_uuid))
    .execute(executor)
    .await
    .map_err(RepositoryError::storage)?;
    Ok(())
}

/// [`ContactRequestRepository`] backed by the `contact_requests` table.
#[derive(Debug, Clone)]
pub struct PgContactRequestRepository {
    pool: PgPool,
}

impl PgContactRequestRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl ContactRequestRepository for PgContactRequestRepository {
    async fn save(&self, request: &ContactRequest) -> Result<(), RepositoryError> {
        write(request, &self.pool).await
    }

    async fn find(&self, id: RequestId) -> Result<Option<ContactRequest>, RepositoryError> {
        sqlx::query_as::<_, RequestRow>(select_requests!("WHERE request_id = $1"))
            .bind(id.as_uuid())
            .fetch_optional(&self.pool)
            .await
            .map_err(RepositoryError::storage)?
            .map(ContactRequest::try_from)
            .transpose()
    }

    async fn all(&self) -> Result<Vec<ContactRequest>, RepositoryError> {
        sqlx::query_as::<_, RequestRow>(select_requests!("ORDER BY received_at DESC, request_id"))
            .fetch_all(&self.pool)
            .await
            .map_err(RepositoryError::storage)?
            .into_iter()
            .map(ContactRequest::try_from)
            .collect()
    }

    async fn count_from(
        &self,
        email: &str,
        since: DateTime<Utc>,
    ) -> Result<usize, RepositoryError> {
        let count: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM contact_requests \
             WHERE lower(email) = lower($1) AND received_at >= $2",
        )
        .bind(email)
        .bind(since)
        .fetch_one(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(usize::try_from(count).unwrap_or(usize::MAX))
    }

    async fn erase_unaccepted(&self, before: DateTime<Utc>) -> Result<u64, RepositoryError> {
        let erased = sqlx::query(
            "DELETE FROM contact_requests WHERE received_at < $1 AND state <> 'accepted'",
        )
        .bind(before)
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(erased.rows_affected())
    }
}
