use chrono::{DateTime, TimeDelta, Utc};
use uuid::Uuid;

use super::{Secret, SecretHash};
use crate::value_objects::AccountId;

/// What a sign-in link lets its holder do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkPurpose {
    /// Register a passkey on an account that has none it can use: the owner's
    /// first one, issued from the command line.
    EnrolPasskey,
    /// Sign in, for an account without a password: a recruiter coming back.
    SignIn,
    /// Open what the owner invited a recruiter to read, signing them in.
    Invitation,
    /// Come back to the client space, signing in.
    ClientSignIn,
    /// Enter the client space for the first time, signing in.
    ClientInvitation,
}

impl LinkPurpose {
    pub const ALL: [Self; 5] = [
        Self::EnrolPasskey,
        Self::SignIn,
        Self::Invitation,
        Self::ClientSignIn,
        Self::ClientInvitation,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::EnrolPasskey => "enrol-passkey",
            Self::SignIn => "sign-in",
            Self::Invitation => "invitation",
            Self::ClientSignIn => "client-sign-in",
            Self::ClientInvitation => "client-invitation",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|purpose| purpose.code() == code)
    }

    /// Whether the link opens the client space.
    pub fn enters_client_space(self) -> bool {
        matches!(self, Self::ClientSignIn | Self::ClientInvitation)
    }

    /// How long a link works: a quarter of an hour, but a fortnight for an
    /// invitation, which waits in a mailbox.
    pub fn lifetime(self) -> TimeDelta {
        match self {
            Self::EnrolPasskey | Self::SignIn | Self::ClientSignIn => LoginLink::LIFETIME,
            Self::Invitation | Self::ClientInvitation => TimeDelta::days(14),
        }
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

/// A link sent once and used once, within the lifetime of its purpose. It
/// may lead somewhere: the presentation an invitation opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginLink {
    hash: SecretHash,
    account: AccountId,
    purpose: LinkPurpose,
    target: Option<Uuid>,
    expires_at: DateTime<Utc>,
    used_at: Option<DateTime<Utc>>,
}

impl LoginLink {
    /// The lifetime of a sign-in link.
    pub const LIFETIME: TimeDelta = TimeDelta::minutes(15);

    /// Issues a link for `account`; the secret goes into the address.
    pub fn issue(account: AccountId, purpose: LinkPurpose, now: DateTime<Utc>) -> (Secret, Self) {
        Self::issue_to(account, purpose, None, now)
    }

    /// Issues a link that leads to `target`.
    pub fn issue_to(
        account: AccountId,
        purpose: LinkPurpose,
        target: Option<Uuid>,
        now: DateTime<Utc>,
    ) -> (Secret, Self) {
        let secret = Secret::generate();
        let link = Self {
            hash: secret.hash(),
            account,
            purpose,
            target,
            expires_at: now + purpose.lifetime(),
            used_at: None,
        };
        (secret, link)
    }

    pub fn restore(
        hash: SecretHash,
        account: AccountId,
        purpose: LinkPurpose,
        target: Option<Uuid>,
        expires_at: DateTime<Utc>,
        used_at: Option<DateTime<Utc>>,
    ) -> Self {
        Self {
            hash,
            account,
            purpose,
            target,
            expires_at,
            used_at,
        }
    }

    /// Where the link leads, if anywhere in particular.
    pub fn target(&self) -> Option<Uuid> {
        self.target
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
            None,
            link.expires_at(),
            Some(now),
        );

        assert_eq!(used.check(now), Err(LoginLinkError::Used));
    }

    #[test]
    fn purposes_read_back() {
        for purpose in LinkPurpose::ALL {
            assert_eq!(LinkPurpose::from_code(purpose.code()), Some(purpose));
        }

        assert_eq!(LinkPurpose::from_code("reset"), None);
    }

    #[test]
    fn an_invitation_waits_a_fortnight() {
        let now = Utc::now();
        let target = Uuid::new_v4();
        let (_, link) = LoginLink::issue_to(
            AccountId::generate(),
            LinkPurpose::Invitation,
            Some(target),
            now,
        );

        assert_eq!(link.target(), Some(target));
        assert_eq!(link.check(now + TimeDelta::days(13)), Ok(()));
        assert_eq!(
            link.check(now + TimeDelta::days(14)),
            Err(LoginLinkError::Expired)
        );
    }
}
