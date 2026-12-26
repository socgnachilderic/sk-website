use std::future::Future;

use chrono::{DateTime, Utc};
use sk_kernel::RepositoryError;
use uuid::Uuid;

use crate::{ContactRequest, Member, Organisation, OrganisationId, RequestId};

/// Persistence port for the [`ContactRequest`]s.
pub trait ContactRequestRepository: Send + Sync {
    /// Keeps the request, replacing it when it is known.
    fn save(
        &self,
        request: &ContactRequest,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn find(
        &self,
        id: RequestId,
    ) -> impl Future<Output = Result<Option<ContactRequest>, RepositoryError>> + Send;

    /// Every request, the latest first.
    fn all(&self) -> impl Future<Output = Result<Vec<ContactRequest>, RepositoryError>> + Send;

    /// How many requests `email` sent since `since`.
    fn count_from(
        &self,
        email: &str,
        since: DateTime<Utc>,
    ) -> impl Future<Output = Result<usize, RepositoryError>> + Send;

    /// Erases the requests received before `before` that were not accepted,
    /// and says how many.
    fn erase_unaccepted(
        &self,
        before: DateTime<Utc>,
    ) -> impl Future<Output = Result<u64, RepositoryError>> + Send;
}

/// Persistence port for the [`Organisation`]s.
pub trait OrganisationRepository: Send + Sync {
    /// Opens an organisation, with its members, for the request it answers:
    /// both are kept, or neither.
    fn open_for(
        &self,
        organisation: &Organisation,
        request: &ContactRequest,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn add_member(
        &self,
        organisation: OrganisationId,
        member: &Member,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// Takes someone out; nothing happens when they were not in.
    fn remove_member(
        &self,
        organisation: OrganisationId,
        account: Uuid,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn find(
        &self,
        id: OrganisationId,
    ) -> impl Future<Output = Result<Option<Organisation>, RepositoryError>> + Send;

    /// The organisations `account` speaks for, by name.
    fn of_account(
        &self,
        account: Uuid,
    ) -> impl Future<Output = Result<Vec<Organisation>, RepositoryError>> + Send;

    /// Every organisation, by name.
    fn all(&self) -> impl Future<Output = Result<Vec<Organisation>, RepositoryError>> + Send;
}
