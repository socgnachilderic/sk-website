use std::fmt;
use std::str::FromStr;

use chrono::{DateTime, TimeDelta, Utc};
use sk_kernel::Language;
use uuid::Uuid;

use crate::error::line;
use crate::{OrganisationId, Person, ValidationError};

/// Names a contact request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RequestId(Uuid);

impl RequestId {
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn from_uuid(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(self) -> Uuid {
        self.0
    }
}

impl fmt::Display for RequestId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for RequestId {
    type Err = uuid::Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value.parse().map(Self)
    }
}

/// What a prospect needs, in their words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Need(String);

impl Need {
    pub const LEAST: usize = 20;
    pub const MOST: usize = 5000;

    /// # Errors
    ///
    /// [`ValidationError`] when it is too short to say anything, or longer
    /// than [`Need::MOST`] characters.
    pub fn new(value: &str) -> Result<Self, ValidationError> {
        let value = value.trim().replace("\r\n", "\n");
        let length = value.chars().count();

        if length < Self::LEAST {
            return Err(ValidationError::NeedTooShort { least: Self::LEAST });
        }

        if length > Self::MOST {
            return Err(ValidationError::TooLong {
                field: "need",
                most: Self::MOST,
            });
        }

        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Where a request stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestState {
    /// Waiting for the owner's answer.
    Received,
    /// Accepted: the organisation opened for it, while it exists.
    Accepted {
        at: DateTime<Utc>,
        organisation: Option<OrganisationId>,
    },
    Declined {
        at: DateTime<Utc>,
    },
}

impl RequestState {
    pub fn code(self) -> &'static str {
        match self {
            Self::Received => "received",
            Self::Accepted { .. } => "accepted",
            Self::Declined { .. } => "declined",
        }
    }
}

/// A prospect's request for a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContactRequest {
    id: RequestId,
    person: Person,
    company: Option<String>,
    need: Need,
    language: Language,
    received_at: DateTime<Utc>,
    state: RequestState,
}

/// What a request is made of, read back from storage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContactRequestRecord {
    pub id: RequestId,
    pub person: Person,
    pub company: Option<String>,
    pub need: Need,
    pub language: Language,
    pub received_at: DateTime<Utc>,
    pub state: RequestState,
}

impl ContactRequest {
    /// How long a request that led to nothing is kept.
    pub const KEPT: TimeDelta = TimeDelta::days(365);
    /// How many requests an address may send in a day.
    pub const MOST_A_DAY: usize = 3;

    /// # Errors
    ///
    /// [`ValidationError::TooLong`] when the company's name is not one.
    pub fn receive(
        person: Person,
        company: Option<&str>,
        need: Need,
        language: Language,
        now: DateTime<Utc>,
    ) -> Result<Self, ValidationError> {
        let company = company
            .filter(|company| !company.trim().is_empty())
            .map(|company| line("company", company, crate::Organisation::LONGEST_NAME))
            .transpose()?;

        Ok(Self {
            id: RequestId::generate(),
            person,
            company,
            need,
            language,
            received_at: now,
            state: RequestState::Received,
        })
    }

    pub fn restore(record: ContactRequestRecord) -> Self {
        let ContactRequestRecord {
            id,
            person,
            company,
            need,
            language,
            received_at,
            state,
        } = record;

        Self {
            id,
            person,
            company,
            need,
            language,
            received_at,
            state,
        }
    }

    /// The owner takes the project: `organisation` was opened for it.
    ///
    /// # Errors
    ///
    /// [`ValidationError::AlreadyAnswered`] unless it was waiting.
    pub fn accept(
        &mut self,
        organisation: OrganisationId,
        now: DateTime<Utc>,
    ) -> Result<(), ValidationError> {
        self.check_waiting()?;
        self.state = RequestState::Accepted {
            at: now,
            organisation: Some(organisation),
        };
        Ok(())
    }

    /// The owner does not take the project.
    ///
    /// # Errors
    ///
    /// [`ValidationError::AlreadyAnswered`] unless it was waiting.
    pub fn decline(&mut self, now: DateTime<Utc>) -> Result<(), ValidationError> {
        self.check_waiting()?;
        self.state = RequestState::Declined { at: now };
        Ok(())
    }

    /// # Errors
    ///
    /// [`ValidationError::AlreadyAnswered`] unless it is waiting.
    pub fn check_waiting(&self) -> Result<(), ValidationError> {
        if self.state == RequestState::Received {
            Ok(())
        } else {
            Err(ValidationError::AlreadyAnswered)
        }
    }

    pub fn id(&self) -> RequestId {
        self.id
    }

    pub fn person(&self) -> &Person {
        &self.person
    }

    pub fn company(&self) -> Option<&str> {
        self.company.as_deref()
    }

    pub fn need(&self) -> &Need {
        &self.need
    }

    /// The language the prospect wrote in, and is answered in.
    pub fn language(&self) -> Language {
        self.language
    }

    pub fn received_at(&self) -> DateTime<Utc> {
        self.received_at
    }

    pub fn state(&self) -> RequestState {
        self.state
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(now: DateTime<Utc>) -> ContactRequest {
        ContactRequest::receive(
            Person::new("Grace", "Hopper", "grace@example.com").expect("a person"),
            Some("  "),
            Need::new("A tool to follow our stock, please.").expect("a need"),
            Language::English,
            now,
        )
        .expect("a request")
    }

    #[test]
    fn a_need_says_something_without_being_a_book() {
        assert!(matches!(
            Need::new("  Hello  "),
            Err(ValidationError::NeedTooShort { .. })
        ));
        assert!(matches!(
            Need::new(&"x".repeat(Need::MOST + 1)),
            Err(ValidationError::TooLong { .. })
        ));
    }

    #[test]
    fn a_request_is_answered_once() {
        let now = Utc::now();
        let mut accepted = request(now);
        let mut declined = request(now);
        assert_eq!(accepted.company(), None);

        accepted
            .accept(OrganisationId::generate(), now)
            .expect("accepted");
        declined.decline(now).expect("declined");

        assert_eq!(accepted.state().code(), "accepted");
        assert_eq!(accepted.decline(now), Err(ValidationError::AlreadyAnswered));
        assert_eq!(
            declined.accept(OrganisationId::generate(), now),
            Err(ValidationError::AlreadyAnswered)
        );
    }
}
