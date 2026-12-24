//! The owner invites a recruiter to read something (a presentation as it was
//! sent), for a while: the access lasts until its end, unless the owner cuts
//! it off; the owner may extend it, or give it back.

use std::fmt;
use std::str::FromStr;

use chrono::{DateTime, TimeDelta, Utc};
use uuid::Uuid;

use crate::ValidationError;
use crate::value_objects::AccountId;

/// Names an invitation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InvitationId(Uuid);

impl InvitationId {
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

impl fmt::Display for InvitationId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for InvitationId {
    type Err = uuid::Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value.parse().map(Self)
    }
}

/// Where an invitation stands at a given moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvitationState {
    /// The access lasts; the recruiter has not opened it yet.
    Sent,
    /// The access lasts, and the recruiter has opened it.
    Opened,
    Expired,
    Revoked,
}

impl InvitationState {
    pub fn code(self) -> &'static str {
        match self {
            Self::Sent => "sent",
            Self::Opened => "opened",
            Self::Expired => "expired",
            Self::Revoked => "revoked",
        }
    }

    /// Whether the recruiter may read what they were invited to.
    pub fn grants_access(self) -> bool {
        matches!(self, Self::Sent | Self::Opened)
    }
}

/// The owner's invitation of a recruiter to read one thing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invitation {
    id: InvitationId,
    account: AccountId,
    resource: Uuid,
    label: String,
    company: Option<String>,
    created_at: DateTime<Utc>,
    expires_at: DateTime<Utc>,
    opened_at: Option<DateTime<Utc>>,
    revoked_at: Option<DateTime<Utc>>,
}

/// What an invitation is made of, read back from storage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvitationRecord {
    pub id: InvitationId,
    pub account: AccountId,
    pub resource: Uuid,
    pub label: String,
    pub company: Option<String>,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub opened_at: Option<DateTime<Utc>>,
    pub revoked_at: Option<DateTime<Utc>>,
}

impl Invitation {
    /// How long an access lasts unless the owner says otherwise.
    pub const DEFAULT_ACCESS: TimeDelta = TimeDelta::days(60);
    /// The longest access the owner may give at once.
    pub const LONGEST_ACCESS: TimeDelta = TimeDelta::days(366);

    /// Invites `account` to read `resource`, named `label`, until
    /// `expires_at`.
    ///
    /// # Errors
    ///
    /// [`ValidationError::InvalidAccessEnd`] when the access would end
    /// before now or more than a year ahead; [`ValidationError::Empty`]
    /// for a blank label.
    pub fn send(
        account: AccountId,
        resource: Uuid,
        label: &str,
        company: Option<&str>,
        expires_at: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<Self, ValidationError> {
        check_end(expires_at, now)?;
        let label = label.trim();

        if label.is_empty() {
            return Err(ValidationError::Empty { field: "label" });
        }

        Ok(Self {
            id: InvitationId::generate(),
            account,
            resource,
            label: label.to_owned(),
            company: company
                .map(str::trim)
                .filter(|company| !company.is_empty())
                .map(str::to_owned),
            created_at: now,
            expires_at,
            opened_at: None,
            revoked_at: None,
        })
    }

    pub fn restore(record: InvitationRecord) -> Self {
        Self {
            id: record.id,
            account: record.account,
            resource: record.resource,
            label: record.label,
            company: record.company,
            created_at: record.created_at,
            expires_at: record.expires_at,
            opened_at: record.opened_at,
            revoked_at: record.revoked_at,
        }
    }

    pub fn state(&self, now: DateTime<Utc>) -> InvitationState {
        if self.revoked_at.is_some() {
            InvitationState::Revoked
        } else if now >= self.expires_at {
            InvitationState::Expired
        } else if self.opened_at.is_some() {
            InvitationState::Opened
        } else {
            InvitationState::Sent
        }
    }

    /// The recruiter opens it; only the first time is kept.
    pub fn open(&mut self, now: DateTime<Utc>) {
        self.opened_at.get_or_insert(now);
    }

    /// Cuts the access off at once.
    pub fn revoke(&mut self, now: DateTime<Utc>) {
        self.revoked_at.get_or_insert(now);
    }

    /// Gives the access until `expires_at`, even after it was cut off.
    ///
    /// # Errors
    ///
    /// [`ValidationError::InvalidAccessEnd`] when it would end before now or
    /// more than a year ahead.
    pub fn extend(
        &mut self,
        expires_at: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<(), ValidationError> {
        check_end(expires_at, now)?;
        self.expires_at = expires_at;
        self.revoked_at = None;
        Ok(())
    }

    pub fn id(&self) -> InvitationId {
        self.id
    }

    pub fn account(&self) -> AccountId {
        self.account
    }

    /// What the recruiter may read: a presentation as it was sent.
    pub fn resource(&self) -> Uuid {
        self.resource
    }

    /// The name of what was sent, for lists and messages.
    pub fn label(&self) -> &str {
        &self.label
    }

    /// The company the recruiter works for.
    pub fn company(&self) -> Option<&str> {
        self.company.as_deref()
    }

    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    pub fn expires_at(&self) -> DateTime<Utc> {
        self.expires_at
    }

    pub fn opened_at(&self) -> Option<DateTime<Utc>> {
        self.opened_at
    }

    pub fn revoked_at(&self) -> Option<DateTime<Utc>> {
        self.revoked_at
    }
}

fn check_end(expires_at: DateTime<Utc>, now: DateTime<Utc>) -> Result<(), ValidationError> {
    if expires_at <= now || expires_at > now + Invitation::LONGEST_ACCESS {
        return Err(ValidationError::InvalidAccessEnd);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn invitation(now: DateTime<Utc>) -> Invitation {
        Invitation::send(
            AccountId::generate(),
            Uuid::new_v4(),
            "Backend at Acme",
            Some("  Acme "),
            now + Invitation::DEFAULT_ACCESS,
            now,
        )
        .expect("an invitation")
    }

    #[test]
    fn an_access_lasts_until_its_end() {
        let now = Utc::now();
        let mut invitation = invitation(now);

        assert_eq!(invitation.company(), Some("Acme"));
        assert_eq!(invitation.state(now), InvitationState::Sent);
        invitation.open(now);
        assert_eq!(invitation.state(now), InvitationState::Opened);
        assert_eq!(
            invitation.state(now + Invitation::DEFAULT_ACCESS),
            InvitationState::Expired
        );
    }

    #[test]
    fn revoking_cuts_off_and_extending_gives_back() {
        let now = Utc::now();
        let mut invitation = invitation(now);

        invitation.revoke(now);
        assert_eq!(invitation.state(now), InvitationState::Revoked);
        assert!(!invitation.state(now).grants_access());

        invitation
            .extend(now + TimeDelta::days(90), now)
            .expect("extended");
        assert_eq!(invitation.state(now), InvitationState::Sent);
        assert_eq!(invitation.expires_at(), now + TimeDelta::days(90));
    }

    #[test]
    fn an_access_ends_within_a_year() {
        let now = Utc::now();

        let past = Invitation::send(AccountId::generate(), Uuid::new_v4(), "x", None, now, now);
        let far = Invitation::send(
            AccountId::generate(),
            Uuid::new_v4(),
            "x",
            None,
            now + TimeDelta::days(400),
            now,
        );

        assert_eq!(past, Err(ValidationError::InvalidAccessEnd));
        assert_eq!(far, Err(ValidationError::InvalidAccessEnd));
    }
}
