use chrono::{DateTime, Utc};
use client_domain::{ContactRequest, Member, Organisation, RequestState};
use sk_kernel::Language;
use uuid::Uuid;

/// A request as the owner reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContactRequestDto {
    pub id: String,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub company: Option<String>,
    pub need: String,
    pub language: Language,
    pub received_at: DateTime<Utc>,
    /// `received`, `accepted` or `declined`.
    pub state: &'static str,
    pub decided_at: Option<DateTime<Utc>>,
    pub organisation: Option<String>,
}

impl From<&ContactRequest> for ContactRequestDto {
    fn from(request: &ContactRequest) -> Self {
        let (decided_at, organisation) = match request.state() {
            RequestState::Received => (None, None),
            RequestState::Accepted { at, organisation } => {
                (Some(at), organisation.map(|id| id.to_string()))
            }
            RequestState::Declined { at } => (Some(at), None),
        };

        Self {
            id: request.id().to_string(),
            first_name: request.person().first_name().to_owned(),
            last_name: request.person().last_name().to_owned(),
            email: request.person().email().to_owned(),
            company: request.company().map(str::to_owned),
            need: request.need().as_str().to_owned(),
            language: request.language(),
            received_at: request.received_at(),
            state: request.state().code(),
            decided_at,
            organisation,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemberDto {
    pub account: Uuid,
    pub name: String,
    pub email: String,
    pub invited_at: DateTime<Utc>,
}

impl From<&Member> for MemberDto {
    fn from(member: &Member) -> Self {
        Self {
            account: member.account,
            name: member.person.full_name(),
            email: member.person.email().to_owned(),
            invited_at: member.invited_at,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrganisationDto {
    pub id: String,
    pub name: String,
    pub created_at: DateTime<Utc>,
    pub members: Vec<MemberDto>,
}

impl From<&Organisation> for OrganisationDto {
    fn from(organisation: &Organisation) -> Self {
        Self {
            id: organisation.id().to_string(),
            name: organisation.name().to_owned(),
            created_at: organisation.created_at(),
            members: organisation.members().iter().map(MemberDto::from).collect(),
        }
    }
}

/// A space opened, and the addresses whose invitation did not leave: they
/// can be sent again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcceptedDto {
    pub organisation: String,
    pub name: String,
    pub undelivered: Vec<String>,
}
