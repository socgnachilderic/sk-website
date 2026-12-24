use chrono::{DateTime, TimeDelta, Utc};
use uuid::Uuid;

use super::SecretHash;
use crate::value_objects::AccountId;

/// Where a one-time code is sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    Email,
    Phone,
}

impl Channel {
    pub fn code(self) -> &'static str {
        match self {
            Self::Email => "email",
            Self::Phone => "phone",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        [Self::Email, Self::Phone]
            .into_iter()
            .find(|channel| channel.code() == code)
    }
}

/// Why a one-time code does not sign in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum OneTimeCodeError {
    #[error("the code is not the one sent")]
    Wrong,
    #[error("the code has expired")]
    Expired,
    #[error("the code has already been used")]
    Used,
    #[error("too many wrong attempts")]
    Exhausted,
}

/// Six digits sent by email or text message, which sign in once, within ten
/// minutes, and stop working after five wrong attempts: a million
/// possibilities leave a guesser one chance in 200,000.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OneTimeCode {
    id: Uuid,
    account: AccountId,
    channel: Channel,
    hash: SecretHash,
    created_at: DateTime<Utc>,
    attempts: u8,
    used_at: Option<DateTime<Utc>>,
}

impl OneTimeCode {
    pub const LIFETIME: TimeDelta = TimeDelta::minutes(10);
    pub const MAX_ATTEMPTS: u8 = 5;
    /// The least time between two codes for one account.
    pub const RESEND_DELAY: TimeDelta = TimeDelta::minutes(1);
    const DIGITS: usize = 6;

    /// A new code: the digits to send, and what to keep of them.
    ///
    /// # Panics
    ///
    /// When the operating system has no random source, which no supported
    /// platform lacks.
    pub fn issue(account: AccountId, channel: Channel, now: DateTime<Utc>) -> (String, Self) {
        let mut bytes = [0_u8; 8];
        getrandom::fill(&mut bytes).expect("the operating system provides random bytes");
        // 2^64 is not a multiple of 10^6: the bias is below 10^-13.
        let digits = format!("{:06}", u64::from_le_bytes(bytes) % 1_000_000);
        let id = Uuid::new_v4();
        let code = Self {
            id,
            account,
            channel,
            hash: Self::hash_of(id, &digits),
            created_at: now,
            attempts: 0,
            used_at: None,
        };
        (digits, code)
    }

    pub fn restore(
        id: Uuid,
        account: AccountId,
        channel: Channel,
        hash: SecretHash,
        created_at: DateTime<Utc>,
        attempts: u8,
        used_at: Option<DateTime<Utc>>,
    ) -> Self {
        Self {
            id,
            account,
            channel,
            hash,
            created_at,
            attempts,
            used_at,
        }
    }

    /// The digits salted with the code's identifier: equal digits sent twice
    /// are stored differently.
    fn hash_of(id: Uuid, digits: &str) -> SecretHash {
        SecretHash::of(&[id.as_bytes().as_slice(), digits.as_bytes()].concat())
    }

    pub fn id(&self) -> Uuid {
        self.id
    }

    pub fn account(&self) -> AccountId {
        self.account
    }

    pub fn channel(&self) -> Channel {
        self.channel
    }

    pub fn hash(&self) -> SecretHash {
        self.hash
    }

    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    pub fn expires_at(&self) -> DateTime<Utc> {
        self.created_at + Self::LIFETIME
    }

    pub fn attempts(&self) -> u8 {
        self.attempts
    }

    pub fn used_at(&self) -> Option<DateTime<Utc>> {
        self.used_at
    }

    /// Whether a new code may be sent to the account yet.
    pub fn allows_another(&self, now: DateTime<Utc>) -> bool {
        now >= self.created_at + Self::RESEND_DELAY
    }

    /// Whether the code can still sign in: unused, not exhausted, not expired.
    pub fn is_pending(&self, now: DateTime<Utc>) -> bool {
        self.used_at.is_none() && self.attempts < Self::MAX_ATTEMPTS && now < self.expires_at()
    }

    /// Checks `typed` against the code. Spaces are ignored: the code is often
    /// shown as `123 456`.
    ///
    /// # Errors
    ///
    /// [`OneTimeCodeError`] tells why the code does not sign in; a wrong code
    /// must be counted as an attempt.
    pub fn check(&self, typed: &str, now: DateTime<Utc>) -> Result<(), OneTimeCodeError> {
        if self.used_at.is_some() {
            return Err(OneTimeCodeError::Used);
        }

        if self.attempts >= Self::MAX_ATTEMPTS {
            return Err(OneTimeCodeError::Exhausted);
        }

        if now >= self.expires_at() {
            return Err(OneTimeCodeError::Expired);
        }

        let digits: String = typed.chars().filter(|c| !c.is_whitespace()).collect();

        if digits.len() != Self::DIGITS || Self::hash_of(self.id, &digits) != self.hash {
            return Err(OneTimeCodeError::Wrong);
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn issued() -> (String, OneTimeCode, DateTime<Utc>) {
        let now = Utc::now();
        let (digits, code) = OneTimeCode::issue(AccountId::generate(), Channel::Email, now);
        (digits, code, now)
    }

    #[test]
    fn six_digits_sign_in_within_ten_minutes() {
        let (digits, code, now) = issued();

        assert_eq!(digits.len(), 6);
        assert!(digits.chars().all(|c| c.is_ascii_digit()));
        assert_eq!(code.check(&digits, now + TimeDelta::minutes(9)), Ok(()));
        assert_eq!(
            code.check(&format!("{} {}", &digits[..3], &digits[3..]), now),
            Ok(())
        );
        assert_eq!(
            code.check(&digits, now + OneTimeCode::LIFETIME),
            Err(OneTimeCodeError::Expired)
        );
    }

    #[test]
    fn other_digits_are_wrong() {
        let (digits, code, now) = issued();
        let other = format!(
            "{:06}",
            (digits.parse::<u32>().expect("digits") + 1) % 1_000_000
        );

        assert_eq!(code.check(&other, now), Err(OneTimeCodeError::Wrong));
        assert_eq!(code.check("12345", now), Err(OneTimeCodeError::Wrong));
    }

    #[test]
    fn a_used_or_exhausted_code_signs_in_no_more() {
        let (digits, code, now) = issued();
        let restore = |attempts, used_at| {
            OneTimeCode::restore(
                code.id(),
                code.account(),
                code.channel(),
                code.hash(),
                code.created_at(),
                attempts,
                used_at,
            )
        };

        assert_eq!(
            restore(0, Some(now)).check(&digits, now),
            Err(OneTimeCodeError::Used)
        );
        assert_eq!(
            restore(OneTimeCode::MAX_ATTEMPTS, None).check(&digits, now),
            Err(OneTimeCodeError::Exhausted)
        );
        assert_eq!(
            restore(OneTimeCode::MAX_ATTEMPTS - 1, None).check(&digits, now),
            Ok(())
        );
    }

    #[test]
    fn another_code_waits_a_minute() {
        let (_, code, now) = issued();

        assert!(!code.allows_another(now + TimeDelta::seconds(59)));
        assert!(code.allows_another(now + OneTimeCode::RESEND_DELAY));
    }

    #[test]
    fn channels_read_back() {
        for channel in [Channel::Email, Channel::Phone] {
            assert_eq!(Channel::from_code(channel.code()), Some(channel));
        }

        assert_eq!(Channel::from_code("pigeon"), None);
    }
}
