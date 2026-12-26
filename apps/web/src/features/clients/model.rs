use serde::{Deserialize, Serialize};

use crate::features::invitations::EntryView;
use crate::i18n::Locale;
use crate::shared::i18n::Moment;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum RequestState {
    Received,
    Accepted,
    Declined,
}

/// A prospect's request, as the owner reads it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct RequestView {
    pub(crate) id: String,
    pub(crate) person: PersonEntry,
    pub(crate) company: Option<String>,
    pub(crate) need: String,
    pub(crate) language: Locale,
    pub(crate) received: Moment,
    pub(crate) state: RequestState,
}

impl RequestView {
    /// What the organisation is called until the owner says otherwise.
    pub(crate) fn organisation(&self) -> String {
        self.company
            .clone()
            .unwrap_or_else(|| self.person.full_name())
    }
}

/// Someone to invite.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct PersonEntry {
    pub(crate) first_name: String,
    pub(crate) last_name: String,
    pub(crate) email: String,
}

impl PersonEntry {
    pub(crate) fn full_name(&self) -> String {
        format!("{} {}", self.first_name, self.last_name)
    }
}

/// What the owner fills to open a space.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct AcceptEntry {
    pub(crate) request: String,
    pub(crate) organisation: String,
    pub(crate) people: Vec<PersonEntry>,
}

impl From<&RequestView> for AcceptEntry {
    fn from(request: &RequestView) -> Self {
        Self {
            request: request.id.clone(),
            organisation: request.organisation(),
            people: vec![request.person.clone()],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct MemberView {
    pub(crate) account: String,
    pub(crate) name: String,
    pub(crate) email: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct OrganisationView {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) members: Vec<MemberView>,
}

/// What the client space shows, by who opens it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum SpaceView {
    /// Nobody signed in: the way in, and the link opened in this browser if
    /// it still works.
    Visitor(Option<EntryView>),
    /// The owner, who has the whole list in the workshop.
    Owner,
    /// The organisations the reader speaks for: none for someone signed in
    /// as something else.
    Open(Vec<OrganisationView>),
}

#[cfg(feature = "ssr")]
mod from_the_context {
    use client_application::{ContactRequestDto, MemberDto, NewMember, OrganisationDto};

    use super::{MemberView, OrganisationView, PersonEntry, RequestState, RequestView};

    impl From<ContactRequestDto> for RequestView {
        fn from(request: ContactRequestDto) -> Self {
            Self {
                id: request.id,
                person: PersonEntry {
                    first_name: request.first_name,
                    last_name: request.last_name,
                    email: request.email,
                },
                company: request.company,
                need: request.need,
                language: request.language.into(),
                received: request.received_at.into(),
                state: match request.state {
                    "accepted" => RequestState::Accepted,
                    "declined" => RequestState::Declined,
                    _ => RequestState::Received,
                },
            }
        }
    }

    impl From<PersonEntry> for NewMember {
        fn from(person: PersonEntry) -> Self {
            Self {
                first_name: person.first_name,
                last_name: person.last_name,
                email: person.email,
            }
        }
    }

    impl From<MemberDto> for MemberView {
        fn from(member: MemberDto) -> Self {
            Self {
                account: member.account.to_string(),
                name: member.name,
                email: member.email,
            }
        }
    }

    impl From<OrganisationDto> for OrganisationView {
        fn from(organisation: OrganisationDto) -> Self {
            Self {
                id: organisation.id,
                name: organisation.name,
                members: organisation
                    .members
                    .into_iter()
                    .map(MemberView::from)
                    .collect(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_person_without_a_company_is_their_own_organisation() {
        let mut request = RequestView {
            id: "1".to_owned(),
            person: PersonEntry {
                first_name: "Grace".to_owned(),
                last_name: "Hopper".to_owned(),
                email: "grace@example.com".to_owned(),
            },
            company: None,
            need: String::new(),
            language: Locale::fr,
            received: Moment(0),
            state: RequestState::Received,
        };
        assert_eq!(AcceptEntry::from(&request).organisation, "Grace Hopper");

        request.company = Some("Acme".to_owned());
        assert_eq!(AcceptEntry::from(&request).organisation, "Acme");
    }
}
