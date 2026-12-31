use std::future::Future;

use chrono::{DateTime, TimeDelta, Utc};
use sk_kernel::{Language, RepositoryError};

use super::{LoginLinkError, ProviderLink, Secret, SecretHash};
use crate::ValidationError;
use crate::value_objects::{AccountId, Email};

/// A person as the identity provider knows them, linked to their account once it
/// exists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderUser {
    /// `github`, `google`.
    pub provider: String,
    /// The provider's stable identifier of the person.
    pub subject: String,
    pub username: String,
}

impl ProviderUser {
    /// # Errors
    ///
    /// [`ValidationError::Empty`] when a part is blank.
    pub fn linked_to(&self, account: AccountId) -> Result<ProviderLink, ValidationError> {
        ProviderLink::new(account, &self.provider, &self.subject, &self.username)
    }
}

/// Someone about to become a member. Their address is theirs: they opened
/// the link sent to it, or the identity provider vouches for it. The account
/// exists once they told their name, never before: an address typed by
/// someone else leaves nothing behind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignUp {
    pub hash: SecretHash,
    pub email: Email,
    /// The name the identity provider gives, to correct or keep.
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub provider: Option<ProviderUser>,
    pub language: Language,
    pub expires_at: DateTime<Utc>,
    pub used_at: Option<DateTime<Utc>>,
}

impl SignUp {
    /// How long there is to finish.
    pub const LIFETIME: TimeDelta = TimeDelta::minutes(30);

    /// A sign-up for `email`, with the secret that carries on with it.
    pub fn open(email: Email, language: Language, now: DateTime<Utc>) -> (Secret, Self) {
        let secret = Secret::generate();
        let sign_up = Self {
            hash: secret.hash(),
            email,
            first_name: None,
            last_name: None,
            provider: None,
            language,
            expires_at: now + Self::LIFETIME,
            used_at: None,
        };
        (secret, sign_up)
    }

    /// # Errors
    ///
    /// [`LoginLinkError`] when it was finished or has expired.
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

/// Persistence port for the [`SignUp`]s, kept until they expire.
pub trait SignUpRepository: Send + Sync {
    fn insert(&self, sign_up: &SignUp) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn find(
        &self,
        hash: SecretHash,
    ) -> impl Future<Output = Result<Option<SignUp>, RepositoryError>> + Send;

    /// Marks one as finished, at once: two requests cannot both succeed.
    /// Returns whether it was not yet.
    fn finish(
        &self,
        hash: SecretHash,
        at: DateTime<Utc>,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send;

    /// How many were opened for `email` since `since`.
    fn count(
        &self,
        email: &Email,
        since: DateTime<Utc>,
    ) -> impl Future<Output = Result<usize, RepositoryError>> + Send;

    /// Erases those that expired before `before`, and says how many.
    fn erase_expired(
        &self,
        before: DateTime<Utc>,
    ) -> impl Future<Output = Result<u64, RepositoryError>> + Send;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sign_up_is_finished_once_and_in_time() {
        let now = Utc::now();
        let email = Email::parse("grace@example.com").expect("valid email");
        let (secret, sign_up) = SignUp::open(email, Language::French, now);

        assert_eq!(sign_up.hash, secret.hash());
        assert_eq!(sign_up.check(now), Ok(()));
        assert_eq!(
            sign_up.check(now + SignUp::LIFETIME),
            Err(LoginLinkError::Expired)
        );
        let finished = SignUp {
            used_at: Some(now),
            ..sign_up
        };
        assert_eq!(finished.check(now), Err(LoginLinkError::Used));
    }
}
