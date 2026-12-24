//! Slowing down whoever keeps guessing: after a few failed sign-ins, the
//! next attempt must wait, a little longer after each new failure.
//!
//! Failures are counted per identifier typed (an account, known or not) and
//! per address the requests come from (many accounts tried from one place).
//! Both are kept as hashes only: an identifier nobody owns is not stored in
//! clear.

use std::future::Future;
use std::net::IpAddr;

use chrono::{DateTime, TimeDelta, Utc};
use sk_kernel::RepositoryError;

use super::{Identifier, SecretHash};

/// Who keeps failing to sign in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Attempter {
    /// The email address or phone number typed, whether an account has it
    /// or not, so that a wait tells nothing about the account.
    Identifier(Identifier),
    /// The address the requests come from.
    Address(IpAddr),
}

impl Attempter {
    /// How the attempter is stored: the hash of its kind and its value.
    pub fn key(&self) -> SecretHash {
        let key = match self {
            Self::Identifier(identifier) => {
                format!("identifier:{}", identifier.to_string().to_lowercase())
            }
            Self::Address(address) => format!("address:{address}"),
        };

        SecretHash::of(key.as_bytes())
    }

    /// Failures allowed before the first wait. An address may be shared by
    /// many people (an office, a mobile network), so it gets more.
    pub fn allowance(&self) -> u32 {
        match self {
            Self::Identifier(_) => 5,
            Self::Address(_) => 20,
        }
    }
}

/// The failed attempts of one attempter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Failures {
    pub count: u32,
    pub last_at: DateTime<Utc>,
}

impl Failures {
    /// Failures older than this are forgotten: the count starts over.
    pub const MEMORY: TimeDelta = TimeDelta::hours(24);

    /// The waits after the allowance is spent, the last one repeating.
    const WAITS: [TimeDelta; 5] = [
        TimeDelta::seconds(30),
        TimeDelta::minutes(1),
        TimeDelta::minutes(5),
        TimeDelta::minutes(15),
        TimeDelta::hours(1),
    ];

    /// Until when the next attempt must wait, given the `allowance`; `None`
    /// while it is not spent.
    pub fn wait_until(&self, allowance: u32) -> Option<DateTime<Utc>> {
        let over = self.count.checked_sub(allowance)?;
        let index = usize::try_from(over).map_or(Self::WAITS.len() - 1, |over| {
            over.min(Self::WAITS.len() - 1)
        });
        Some(self.last_at + Self::WAITS[index])
    }

    /// Whether an attempt made `now` must still wait.
    pub fn holds_back(&self, allowance: u32, now: DateTime<Utc>) -> bool {
        self.wait_until(allowance).is_some_and(|until| now < until)
    }
}

/// Persistence port for the failed sign-ins.
pub trait ThrottleRepository: Send + Sync {
    /// The failures of `key` since [`Failures::MEMORY`] before `now`.
    fn failures(
        &self,
        key: SecretHash,
        now: DateTime<Utc>,
    ) -> impl Future<Output = Result<Option<Failures>, RepositoryError>> + Send;

    /// Counts a failure of `key` at `now`, starting over when the previous
    /// ones are older than [`Failures::MEMORY`], at once: two failures at the
    /// same time are both counted. Returns the failures so far.
    fn record_failure(
        &self,
        key: SecretHash,
        now: DateTime<Utc>,
    ) -> impl Future<Output = Result<Failures, RepositoryError>> + Send;

    /// Forgets the failures of `key`, after it signed in.
    fn forget(&self, key: SecretHash) -> impl Future<Output = Result<(), RepositoryError>> + Send;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn failures(count: u32) -> Failures {
        Failures {
            count,
            last_at: DateTime::UNIX_EPOCH,
        }
    }

    #[test]
    fn the_allowance_is_free() {
        for count in 0..5 {
            assert!(
                !failures(count).holds_back(5, DateTime::UNIX_EPOCH),
                "{count}"
            );
        }

        assert_eq!(failures(4).wait_until(5), None);
    }

    #[test]
    fn each_failure_past_the_allowance_waits_longer() {
        let waits: Vec<_> = (5..=11)
            .map(|count| failures(count).wait_until(5).expect("a wait") - DateTime::UNIX_EPOCH)
            .collect();

        assert_eq!(
            waits,
            [
                TimeDelta::seconds(30),
                TimeDelta::minutes(1),
                TimeDelta::minutes(5),
                TimeDelta::minutes(15),
                TimeDelta::hours(1),
                TimeDelta::hours(1),
                TimeDelta::hours(1),
            ]
        );
    }

    #[test]
    fn the_wait_ends() {
        let spent = failures(6);
        let start = DateTime::UNIX_EPOCH;

        assert!(spent.holds_back(5, start + TimeDelta::seconds(59)));
        assert!(!spent.holds_back(5, start + TimeDelta::minutes(1)));
    }

    #[test]
    fn an_identifier_is_the_same_however_it_is_written() {
        let one: Identifier = "Owner@Example.com".parse().expect("an email");
        let other: Identifier = "owner@example.com".parse().expect("an email");
        let phone: Identifier = "+237 6 90 00 00 00".parse().expect("a phone");
        let same_phone: Identifier = "00237690000000".parse().expect("a phone");

        assert_eq!(
            Attempter::Identifier(one).key(),
            Attempter::Identifier(other).key()
        );
        assert_eq!(
            Attempter::Identifier(phone).key(),
            Attempter::Identifier(same_phone).key()
        );
    }

    #[test]
    fn an_address_and_an_identifier_never_share_a_count() {
        let address: IpAddr = "203.0.113.7".parse().expect("an address");
        let identifier: Identifier = "owner@example.com".parse().expect("an email");

        assert_ne!(
            Attempter::Address(address).key(),
            Attempter::Identifier(identifier).key()
        );
        assert!(Attempter::Address(address).allowance() > 5);
    }
}
