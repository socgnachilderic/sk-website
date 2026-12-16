use chrono::{DateTime, TimeDelta, Utc};

use super::{Secret, SecretHash};
use crate::value_objects::AccountId;

/// What a sign-in link lets its holder do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkPurpose {
    /// Register a passkey on an account that has none it can use: the owner's
    /// first one, issued from the command line.
    EnrolPasskey,
}

impl LinkPurpose {
    pub fn code(self) -> &'static str {
        match self {
            Self::EnrolPasskey => "enrol-passkey",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        (code == Self::EnrolPasskey.code()).then_some(Self::EnrolPasskey)
    }
}

/// Why a sign-in link cannot be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum LoginLinkError {
    #[error("the link has expired")]
    Expired,
    #[error("the link has already been used")]
    Used,
}

/// A link sent once, used once, within a quarter of an hour.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginLink {
    hash: SecretHash,
    account: AccountId,
    purpose: LinkPurpose,
    expires_at: DateTime<Utc>,
    used_at: Option<DateTime<Utc>>,
}

impl LoginLink {
    pub const LIFETIME: TimeDelta = TimeDelta::minutes(15);

    /// Issues a link for `account`; the secret goes into the address.
    pub fn issue(account: AccountId, purpose: LinkPurpose, now: DateTime<Utc>) -> (Secret, Self) {
        let secret = Secret::generate();
        let link = Self {
            hash: secret.hash(),
            account,
            purpose,
            expires_at: now + Self::LIFETIME,
            used_at: None,
        };
        (secret, link)
    }

    pub fn restore(
        hash: SecretHash,
        account: AccountId,
        purpose: LinkPurpose,
        expires_at: DateTime<Utc>,
        used_at: Option<DateTime<Utc>>,
    ) -> Self {
        Self {
            hash,
            account,
            purpose,
            expires_at,
            used_at,
        }
    }

    pub fn hash(&self) -> SecretHash {
        self.hash
    }

    pub fn account(&self) -> AccountId {
        self.account
    }

    pub fn purpose(&self) -> LinkPurpose {
        self.purpose
    }

    pub fn expires_at(&self) -> DateTime<Utc> {
        self.expires_at
    }

    pub fn used_at(&self) -> Option<DateTime<Utc>> {
        self.used_at
    }

    /// # Errors
    ///
    /// [`LoginLinkError`] when the link was used or has expired.
    pub fn check(&self, now: DateTime<Utc>) -> Result<(), LoginLinkError> {
        if self.used_at.is_some() {
            Err(LoginLinkError::Used)
        } else if now >= self.expires_at {
            Err(LoginLinkError::Expired)
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_works_for_a_quarter_of_an_hour() {
        let now = Utc::now();
        let (secret, link) =
            LoginLink::issue(AccountId::generate(), LinkPurpose::EnrolPasskey, now);

        assert_eq!(link.hash(), secret.hash());
        assert_eq!(link.check(now + TimeDelta::minutes(14)), Ok(()));
        assert_eq!(
            link.check(now + LoginLink::LIFETIME),
            Err(LoginLinkError::Expired)
        );
    }

    #[test]
    fn a_used_link_is_refused() {
        let now = Utc::now();
        let (_, link) = LoginLink::issue(AccountId::generate(), LinkPurpose::EnrolPasskey, now);
        let used = LoginLink::restore(
            link.hash(),
            link.account(),
            link.purpose(),
            link.expires_at(),
            Some(now),
        );

        assert_eq!(used.check(now), Err(LoginLinkError::Used));
    }

    #[test]
    fn purposes_read_back() {
        let purpose = LinkPurpose::EnrolPasskey;
        assert_eq!(LinkPurpose::from_code(purpose.code()), Some(purpose));
        assert_eq!(LinkPurpose::from_code("reset"), None);
    }
}
