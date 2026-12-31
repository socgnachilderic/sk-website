use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use identity_application::ports::{
    IdentityProvider, NewProviderUser, ProviderError, ProviderIdentity, SocialAnswer,
    SocialIdentity, SocialProvider, SocialProviders,
};
use identity_domain::access::{Identifier, ProviderLink, Secret};

use super::Casdoor;

/// Stops asking a provider that just failed to answer, for a while: during an
/// outage, sign-ins go straight to the site's own mechanism instead of each
/// waiting for a time-out. The first request after the pause asks again.
#[derive(Debug)]
pub struct Guarded<P> {
    provider: P,
    pause: Duration,
    away_until: Mutex<Option<Instant>>,
}

impl<P: IdentityProvider> Guarded<P> {
    pub fn new(provider: P, pause: Duration) -> Self {
        Self {
            provider,
            pause,
            away_until: Mutex::new(None),
        }
    }

    fn away_until(&self) -> std::sync::MutexGuard<'_, Option<Instant>> {
        self.away_until
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether the provider is still taken as away.
    fn resting(&self) -> Result<(), ProviderError> {
        match *self.away_until() {
            Some(until) if Instant::now() < until => Err(ProviderError::Unreachable(format!(
                "{} did not answer a moment ago",
                self.provider.name()
            ))),
            _ => Ok(()),
        }
    }

    /// Notes how the provider answered, and logs when it goes away or comes
    /// back.
    fn note<T>(&self, result: Result<T, ProviderError>) -> Result<T, ProviderError> {
        let mut away_until = self.away_until();

        match &result {
            Err(ProviderError::Unreachable(reason)) => {
                if away_until.is_none() {
                    tracing::warn!(
                        provider = self.provider.name(),
                        %reason,
                        "identity provider away: the site signs in alone"
                    );
                }

                *away_until = Some(Instant::now() + self.pause);
            }
            other => {
                if let Err(ProviderError::Refused(reason)) = other {
                    tracing::info!(provider = self.provider.name(), %reason, "identity provider refused");
                }

                if away_until.take().is_some() {
                    tracing::info!(provider = self.provider.name(), "identity provider back");
                }
            }
        }

        result
    }
}

impl<P: IdentityProvider> IdentityProvider for Guarded<P> {
    fn name(&self) -> &'static str {
        self.provider.name()
    }

    async fn sign_in_with_password(
        &self,
        identifier: &Identifier,
        password: &str,
    ) -> Result<ProviderIdentity, ProviderError> {
        self.resting()?;
        self.note(
            self.provider
                .sign_in_with_password(identifier, password)
                .await,
        )
    }

    async fn send_code(&self, identifier: &Identifier) -> Result<(), ProviderError> {
        self.resting()?;
        self.note(self.provider.send_code(identifier).await)
    }

    async fn sign_in_with_code(
        &self,
        identifier: &Identifier,
        code: &str,
    ) -> Result<ProviderIdentity, ProviderError> {
        self.resting()?;
        self.note(self.provider.sign_in_with_code(identifier, code).await)
    }

    async fn register(&self, user: &NewProviderUser) -> Result<ProviderIdentity, ProviderError> {
        self.resting()?;
        self.note(self.provider.register(user).await)
    }

    async fn set_password(&self, link: &ProviderLink, password: &str) -> Result<(), ProviderError> {
        self.resting()?;
        self.note(self.provider.set_password(link, password).await)
    }
}

impl SocialProviders for Guarded<Casdoor> {
    async fn offered(&self) -> Vec<SocialProvider> {
        if self.resting().is_err() {
            return Vec::new();
        }

        self.note(self.provider.read_offered().await)
            .unwrap_or_default()
    }

    async fn address(&self, name: &str, proof: &Secret) -> Option<String> {
        self.offered()
            .await
            .iter()
            .any(|provider| provider.name == name)
            .then(|| self.provider.address_of(name, proof))?
    }

    async fn identify(
        &self,
        answer: &SocialAnswer,
        proof: &Secret,
    ) -> Result<SocialIdentity, ProviderError> {
        self.resting()?;
        self.note(self.provider.recognise(answer, proof).await)
    }
}
