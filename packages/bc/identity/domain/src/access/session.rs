use chrono::{DateTime, TimeDelta, Utc};

use super::{Secret, SecretHash};
use crate::value_objects::AccountId;

/// A signed-in browser: the cookie holds the secret, the website its hash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    hash: SecretHash,
    account: AccountId,
    created_at: DateTime<Utc>,
    expires_at: DateTime<Utc>,
}

impl Session {
    /// How long a session lasts: the owner signs in again every two weeks.
    pub const LIFETIME: TimeDelta = TimeDelta::days(14);

    /// Opens a session for `account`; the secret goes into the cookie.
    pub fn open(account: AccountId, now: DateTime<Utc>) -> (Secret, Self) {
        let secret = Secret::generate();
        let session = Self {
            hash: secret.hash(),
            account,
            created_at: now,
            expires_at: now + Self::LIFETIME,
        };
        (secret, session)
    }

    pub fn restore(
        hash: SecretHash,
        account: AccountId,
        created_at: DateTime<Utc>,
        expires_at: DateTime<Utc>,
    ) -> Self {
        Self {
            hash,
            account,
            created_at,
            expires_at,
        }
    }

    pub fn hash(&self) -> SecretHash {
        self.hash
    }

    pub fn account(&self) -> AccountId {
        self.account
    }

    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    pub fn expires_at(&self) -> DateTime<Utc> {
        self.expires_at
    }

    pub fn is_active(&self, now: DateTime<Utc>) -> bool {
        now < self.expires_at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_lasts_its_lifetime() {
        let now = Utc::now();
        let (secret, session) = Session::open(AccountId::generate(), now);

        assert_eq!(session.hash(), secret.hash());
        assert!(session.is_active(now + Session::LIFETIME - TimeDelta::seconds(1)));
        assert!(!session.is_active(now + Session::LIFETIME));
    }
}
