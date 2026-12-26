use client_domain::{
    ContactRequestRepository, Organisation, OrganisationId, OrganisationRepository,
};
use sk_kernel::{Actor, Grant, QueryHandler};

use crate::{ClientError, ClientQueryHandler, ContactRequestDto, OrganisationDto};

/// The organisation `id`, when `actor` may see it: the owner, or one of its
/// members. Every read and write of what belongs to an organisation goes
/// through here, and someone else's answers as one that does not exist.
pub(crate) async fn organisation_for<O: OrganisationRepository>(
    organisations: &O,
    actor: &Actor,
    id: &str,
) -> Result<Organisation, ClientError> {
    let account = actor.signed_in()?;
    let id: OrganisationId = id.parse().map_err(|_| ClientError::UnknownOrganisation)?;
    organisations
        .find(id)
        .await?
        .filter(|organisation| actor.holds(Grant::Owner) || organisation.has(account))
        .ok_or(ClientError::UnknownOrganisation)
}

/// The requests received, the latest first.
#[derive(Debug, Clone)]
pub struct ListContactRequests {
    pub actor: Actor,
}

impl<R, O> QueryHandler<ListContactRequests> for ClientQueryHandler<R, O>
where
    R: ContactRequestRepository,
    O: OrganisationRepository,
{
    type Output = Vec<ContactRequestDto>;
    type Error = ClientError;

    async fn handle(
        &self,
        query: ListContactRequests,
    ) -> Result<Vec<ContactRequestDto>, ClientError> {
        query.actor.require(Grant::Owner)?;
        let requests = self.requests.all().await?;
        Ok(requests.iter().map(ContactRequestDto::from).collect())
    }
}

/// Every organisation, for the owner.
#[derive(Debug, Clone)]
pub struct ListOrganisations {
    pub actor: Actor,
}

impl<R, O> QueryHandler<ListOrganisations> for ClientQueryHandler<R, O>
where
    R: ContactRequestRepository,
    O: OrganisationRepository,
{
    type Output = Vec<OrganisationDto>;
    type Error = ClientError;

    async fn handle(&self, query: ListOrganisations) -> Result<Vec<OrganisationDto>, ClientError> {
        query.actor.require(Grant::Owner)?;
        let organisations = self.organisations.all().await?;
        Ok(organisations.iter().map(OrganisationDto::from).collect())
    }
}

/// The organisations the account signed in speaks for.
#[derive(Debug, Clone)]
pub struct MyOrganisations {
    pub actor: Actor,
}

impl<R, O> QueryHandler<MyOrganisations> for ClientQueryHandler<R, O>
where
    R: ContactRequestRepository,
    O: OrganisationRepository,
{
    type Output = Vec<OrganisationDto>;
    type Error = ClientError;

    async fn handle(&self, query: MyOrganisations) -> Result<Vec<OrganisationDto>, ClientError> {
        let account = query.actor.signed_in()?;
        let organisations = self.organisations.of_account(account).await?;
        Ok(organisations.iter().map(OrganisationDto::from).collect())
    }
}

/// One organisation, for the owner and its members.
#[derive(Debug, Clone)]
pub struct GetOrganisation {
    pub actor: Actor,
    pub id: String,
}

impl<R, O> QueryHandler<GetOrganisation> for ClientQueryHandler<R, O>
where
    R: ContactRequestRepository,
    O: OrganisationRepository,
{
    type Output = OrganisationDto;
    type Error = ClientError;

    async fn handle(&self, query: GetOrganisation) -> Result<OrganisationDto, ClientError> {
        let organisation =
            organisation_for(self.organisations.as_ref(), &query.actor, &query.id).await?;
        Ok(OrganisationDto::from(&organisation))
    }
}
