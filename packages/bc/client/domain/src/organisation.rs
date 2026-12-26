use std::fmt;
use std::str::FromStr;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::error::line;
use crate::{Person, ValidationError};

/// Names an organisation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OrganisationId(Uuid);

impl OrganisationId {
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

impl fmt::Display for OrganisationId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for OrganisationId {
    type Err = uuid::Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value.parse().map(Self)
    }
}

/// Someone who follows the work in the name of an organisation. Their
/// account belongs to the identity context; the name and address are those
/// they were invited with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    pub account: Uuid,
    pub person: Person,
    /// The account that invited them: the owner's, or a colleague's.
    pub invited_by: Option<Uuid>,
    pub invited_at: DateTime<Utc>,
}

/// A client: a company or a person, and those who speak for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Organisation {
    id: OrganisationId,
    name: String,
    created_at: DateTime<Utc>,
    members: Vec<Member>,
}

impl Organisation {
    pub const LONGEST_NAME: usize = 120;
    /// Enough for a client's team, and a bound on the emails one member can
    /// have the site send.
    pub const MOST_MEMBERS: usize = 25;

    /// # Errors
    ///
    /// [`ValidationError`] when the name is blank or too long.
    pub fn open(name: &str, now: DateTime<Utc>) -> Result<Self, ValidationError> {
        Self::restore(OrganisationId::generate(), name, now, Vec::new())
    }

    /// An organisation as stored.
    ///
    /// # Errors
    ///
    /// [`ValidationError`] when the name is blank or too long.
    pub fn restore(
        id: OrganisationId,
        name: &str,
        created_at: DateTime<Utc>,
        members: Vec<Member>,
    ) -> Result<Self, ValidationError> {
        Ok(Self {
            id,
            name: line("organisation", name, Self::LONGEST_NAME)?,
            created_at,
            members,
        })
    }

    /// Whether `person` may join.
    ///
    /// # Errors
    ///
    /// [`ValidationError::AlreadyMember`] when their address is known here,
    /// [`ValidationError::TooManyMembers`] when there is no room left.
    pub fn check_room_for(&self, person: &Person) -> Result<(), ValidationError> {
        if self
            .members
            .iter()
            .any(|member| member.person.email() == person.email())
        {
            return Err(ValidationError::AlreadyMember);
        }

        if self.members.len() >= Self::MOST_MEMBERS {
            return Err(ValidationError::TooManyMembers {
                most: Self::MOST_MEMBERS,
            });
        }

        Ok(())
    }

    /// Adds someone.
    ///
    /// # Errors
    ///
    /// As [`Organisation::check_room_for`], and
    /// [`ValidationError::AlreadyMember`] when their account is known here.
    pub fn join(&mut self, member: Member) -> Result<(), ValidationError> {
        self.check_room_for(&member.person)?;

        if self.has(member.account) {
            return Err(ValidationError::AlreadyMember);
        }

        self.members.push(member);
        Ok(())
    }

    /// Whether `account` speaks for the organisation: the one rule deciding
    /// who sees what belongs to it, besides the owner.
    pub fn has(&self, account: Uuid) -> bool {
        self.member(account).is_some()
    }

    pub fn member(&self, account: Uuid) -> Option<&Member> {
        self.members.iter().find(|member| member.account == account)
    }

    pub fn id(&self) -> OrganisationId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    /// Its people, the first invited first.
    pub fn members(&self) -> &[Member] {
        &self.members
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn member(email: &str) -> Member {
        Member {
            account: Uuid::new_v4(),
            person: Person::new("Grace", "Hopper", email).expect("a person"),
            invited_by: None,
            invited_at: Utc::now(),
        }
    }

    #[test]
    fn nobody_joins_twice() {
        let mut acme = Organisation::open(" Acme ", Utc::now()).expect("an organisation");
        let grace = member("grace@example.com");
        acme.join(grace.clone()).expect("joined");

        assert_eq!(acme.name(), "Acme");
        assert!(acme.has(grace.account));
        assert!(!acme.has(Uuid::new_v4()));
        assert_eq!(
            acme.join(member("Grace@example.com")),
            Err(ValidationError::AlreadyMember)
        );
        assert_eq!(
            acme.join(Member {
                person: member("other@example.com").person,
                ..grace
            }),
            Err(ValidationError::AlreadyMember)
        );
    }

    #[test]
    fn an_organisation_has_a_bounded_team() {
        let mut acme = Organisation::open("Acme", Utc::now()).expect("an organisation");

        for index in 0..Organisation::MOST_MEMBERS {
            acme.join(member(&format!("person{index}@example.com")))
                .expect("joined");
        }

        assert!(matches!(
            acme.join(member("late@example.com")),
            Err(ValidationError::TooManyMembers { .. })
        ));
    }
}
