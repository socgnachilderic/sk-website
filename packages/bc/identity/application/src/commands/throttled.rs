//! Signing in, slowed down for whoever keeps failing: a password, a one-time
//! code or a recovery code is not even checked while its attempter must
//! wait. A wrong guess counts against the identifier typed and the address
//! it comes from; signing in forgets the identifier's failures, not the
//! address's, which another account might be guessing from.

use std::net::IpAddr;
use std::sync::Arc;

use chrono::Utc;
use identity_domain::access::{Attempter, Identifier, ThrottleRepository};
use sk_kernel::CommandHandler;

use super::{SignInWithCode, SignInWithPassword, SignInWithRecoveryCode};
use crate::{IdentityError, IssuedSecret};

/// A sign-in attempt: who makes it.
pub trait Attempt {
    /// The address the attempt comes from, when known.
    fn origin(&self) -> Option<IpAddr>;

    /// The identifier typed, when the attempt names an account.
    fn identifier(&self) -> Option<&str>;

    /// Every attempter the attempt counts against.
    fn attempters(&self) -> Vec<Attempter> {
        let identifier = self
            .identifier()
            .and_then(|identifier| identifier.parse::<Identifier>().ok())
            .map(Attempter::Identifier);
        identifier
            .into_iter()
            .chain(self.origin().map(Attempter::Address))
            .collect()
    }
}

impl Attempt for SignInWithPassword {
    fn origin(&self) -> Option<IpAddr> {
        self.origin
    }

    fn identifier(&self) -> Option<&str> {
        Some(&self.identifier)
    }
}

impl Attempt for SignInWithCode {
    fn origin(&self) -> Option<IpAddr> {
        self.origin
    }

    fn identifier(&self) -> Option<&str> {
        Some(&self.identifier)
    }
}

impl Attempt for SignInWithRecoveryCode {
    fn origin(&self) -> Option<IpAddr> {
        self.origin
    }

    fn identifier(&self) -> Option<&str> {
        None
    }
}

/// Wraps a sign-in handler so that whoever keeps failing must wait.
#[derive(Debug)]
pub struct Throttled<H, T> {
    inner: Arc<H>,
    failures: Arc<T>,
}

impl<H, T> Throttled<H, T> {
    pub fn new(inner: Arc<H>, failures: Arc<T>) -> Self {
        Self { inner, failures }
    }
}

/// Whether `error` is a wrong guess, which counts; a malformed identifier or
/// a broken database does not.
fn is_wrong_guess(error: &IdentityError) -> bool {
    matches!(
        error,
        IdentityError::InvalidCredentials
            | IdentityError::InvalidOneTimeCode
            | IdentityError::InvalidRecoveryCode
    )
}

impl<C, H, T> CommandHandler<C> for Throttled<H, T>
where
    C: Attempt + Send + 'static,
    H: CommandHandler<C, Output = IssuedSecret, Error = IdentityError>,
    T: ThrottleRepository,
{
    type Output = IssuedSecret;
    type Error = IdentityError;

    async fn handle(&self, command: C) -> Result<IssuedSecret, IdentityError> {
        let attempters = command.attempters();
        let now = Utc::now();

        for attempter in &attempters {
            if let Some(failures) = self.failures.failures(attempter.key(), now).await?
                && let Some(until) = failures.wait_until(attempter.allowance())
                && now < until
            {
                return Err(IdentityError::TooManyAttempts { until });
            }
        }

        let result = self.inner.handle(command).await;

        match &result {
            Ok(_) => {
                for attempter in &attempters {
                    if matches!(attempter, Attempter::Identifier(_)) {
                        self.failures.forget(attempter.key()).await?;
                    }
                }
            }
            Err(error) if is_wrong_guess(error) => {
                let now = Utc::now();

                for attempter in &attempters {
                    let failures = self.failures.record_failure(attempter.key(), now).await?;

                    if failures.count == attempter.allowance() {
                        tracing::warn!(
                            kind = match attempter {
                                Attempter::Identifier(_) => "identifier",
                                Attempter::Address(_) => "address",
                            },
                            "repeated sign-in failures: the next attempts must wait"
                        );
                    }
                }
            }
            Err(_) => {}
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{CredentialsHandler, SessionHandler};
    use crate::testing::{
        FakeProvider, InMemoryAccessRepository, InMemoryAccountRepository, InMemoryThrottle,
        RecordingSender, profile,
    };
    use identity_domain::Account;
    use identity_domain::access::{AccessRepository, PasswordDigest, ThrottleRepository};

    const PASSWORD: &str = "correct horse battery staple";

    type Credentials = CredentialsHandler<
        InMemoryAccountRepository,
        InMemoryAccessRepository,
        RecordingSender,
        FakeProvider,
    >;

    async fn handler() -> (
        Arc<InMemoryThrottle>,
        Throttled<Credentials, InMemoryThrottle>,
    ) {
        let owner = Account::register_owner(profile("owner@example.com"));
        let access = Arc::new(InMemoryAccessRepository::default());
        access
            .set_password(owner.id(), &PasswordDigest::copy_of(PASSWORD), Utc::now())
            .await
            .expect("password set");
        let credentials = CredentialsHandler::new(
            Arc::new(InMemoryAccountRepository::with(vec![owner])),
            access,
            Arc::new(RecordingSender::default()),
            Arc::new(FakeProvider::default()),
        );
        let throttle = Arc::new(InMemoryThrottle::default());
        (
            throttle.clone(),
            Throttled::new(Arc::new(credentials), throttle),
        )
    }

    fn attempt(identifier: &str, password: &str, origin: &str) -> SignInWithPassword {
        SignInWithPassword {
            identifier: identifier.to_owned(),
            password: password.to_owned(),
            origin: Some(origin.parse().expect("an address")),
        }
    }

    #[tokio::test]
    async fn the_right_password_waits_once_too_many_were_wrong() {
        let (_, sign_in) = handler().await;

        for _ in 0..5 {
            let result = sign_in
                .handle(attempt("owner@example.com", "wrong", "203.0.113.7"))
                .await;
            assert!(matches!(result, Err(IdentityError::InvalidCredentials)));
        }

        let result = sign_in
            .handle(attempt("owner@example.com", PASSWORD, "198.51.100.1"))
            .await;

        assert!(matches!(result, Err(IdentityError::TooManyAttempts { .. })));
    }

    #[tokio::test]
    async fn an_unknown_identifier_waits_like_a_known_one() {
        let (_, sign_in) = handler().await;

        for _ in 0..5 {
            let _ = sign_in
                .handle(attempt("nobody@example.com", "wrong", "203.0.113.7"))
                .await;
        }

        let result = sign_in
            .handle(attempt("nobody@example.com", "wrong", "198.51.100.1"))
            .await;

        assert!(matches!(result, Err(IdentityError::TooManyAttempts { .. })));
    }

    #[tokio::test]
    async fn one_address_guessing_many_accounts_waits() {
        let (_, sign_in) = handler().await;

        for n in 0..20 {
            let _ = sign_in
                .handle(attempt(
                    &format!("guess{n}@example.com"),
                    "wrong",
                    "203.0.113.7",
                ))
                .await;
        }

        let result = sign_in
            .handle(attempt("owner@example.com", PASSWORD, "203.0.113.7"))
            .await;

        assert!(matches!(result, Err(IdentityError::TooManyAttempts { .. })));
    }

    #[tokio::test]
    async fn signing_in_forgets_the_identifier_failures() {
        let (throttle, sign_in) = handler().await;

        for _ in 0..4 {
            let _ = sign_in
                .handle(attempt("owner@example.com", "wrong", "203.0.113.7"))
                .await;
        }

        sign_in
            .handle(attempt("owner@example.com", PASSWORD, "203.0.113.7"))
            .await
            .expect("signed in");

        let identifier = Attempter::Identifier("owner@example.com".parse().expect("an email"));
        let address = Attempter::Address("203.0.113.7".parse().expect("an address"));
        let now = Utc::now();
        assert_eq!(
            throttle
                .failures(identifier.key(), now)
                .await
                .expect("read"),
            None
        );
        assert_eq!(
            throttle
                .failures(address.key(), now)
                .await
                .expect("read")
                .map(|failures| failures.count),
            Some(4)
        );
    }

    #[tokio::test]
    async fn a_malformed_identifier_is_not_a_guess() {
        let (throttle, sign_in) = handler().await;

        let result = sign_in
            .handle(attempt("not an identifier", "wrong", "203.0.113.7"))
            .await;

        assert!(matches!(result, Err(IdentityError::Validation(_))));
        assert_eq!(throttle.len(), 0);
    }

    #[tokio::test]
    async fn recovery_codes_are_counted_per_address() {
        let access = Arc::new(InMemoryAccessRepository::default());
        let throttle = Arc::new(InMemoryThrottle::default());
        let sessions = Throttled::new(Arc::new(SessionHandler::new(access)), throttle.clone());
        let origin = Some("203.0.113.7".parse().expect("an address"));

        for _ in 0..20 {
            let _ = sessions
                .handle(SignInWithRecoveryCode {
                    code: "ABCD-EFGH-JKMN".to_owned(),
                    origin,
                })
                .await;
        }

        let result = sessions
            .handle(SignInWithRecoveryCode {
                code: "ABCD-EFGH-JKMN".to_owned(),
                origin,
            })
            .await;

        assert!(matches!(result, Err(IdentityError::TooManyAttempts { .. })));
        assert_eq!(throttle.len(), 1);
    }
}
