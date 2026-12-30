//! The outside identity provider that checks passwords and codes first:
//! Casdoor today. Another one is another adapter here and another variant of
//! [`ConfiguredProvider`]; the use cases only know the
//! [`IdentityProvider`] port.

mod casdoor;
mod guard;

use std::time::Duration;

pub use casdoor::{Casdoor, CasdoorSettings, InvalidCasdoor};
pub use guard::Guarded;
use identity_application::ports::{
    IdentityProvider, NewProviderUser, ProviderError, ProviderIdentity, SocialAnswer,
    SocialIdentity, SocialProvider, SocialProviders,
};
use identity_domain::access::{Identifier, ProviderLink, Secret};

/// The provider the configuration names, or none: the site's own mechanism
/// then works alone, as it does while a provider is away.
#[derive(Debug)]
pub enum ConfiguredProvider {
    Casdoor(Box<Guarded<Casdoor>>),
    None,
}

impl ConfiguredProvider {
    /// How long a provider that did not answer is left alone.
    pub const PAUSE: Duration = Duration::from_secs(30);

    pub fn casdoor(casdoor: Casdoor) -> Self {
        Self::Casdoor(Box::new(Guarded::new(casdoor, Self::PAUSE)))
    }

    fn none() -> ProviderError {
        ProviderError::Unreachable("no identity provider is configured".to_owned())
    }
}

impl IdentityProvider for ConfiguredProvider {
    fn name(&self) -> &'static str {
        match self {
            Self::Casdoor(provider) => provider.name(),
            Self::None => "none",
        }
    }

    async fn sign_in_with_password(
        &self,
        identifier: &Identifier,
        password: &str,
    ) -> Result<ProviderIdentity, ProviderError> {
        match self {
            Self::Casdoor(provider) => provider.sign_in_with_password(identifier, password).await,
            Self::None => Err(Self::none()),
        }
    }

    async fn send_code(&self, identifier: &Identifier) -> Result<(), ProviderError> {
        match self {
            Self::Casdoor(provider) => provider.send_code(identifier).await,
            Self::None => Err(Self::none()),
        }
    }

    async fn sign_in_with_code(
        &self,
        identifier: &Identifier,
        code: &str,
    ) -> Result<ProviderIdentity, ProviderError> {
        match self {
            Self::Casdoor(provider) => provider.sign_in_with_code(identifier, code).await,
            Self::None => Err(Self::none()),
        }
    }

    async fn register(&self, user: &NewProviderUser) -> Result<ProviderIdentity, ProviderError> {
        match self {
            Self::Casdoor(provider) => provider.register(user).await,
            Self::None => Err(Self::none()),
        }
    }

    async fn set_password(&self, link: &ProviderLink, password: &str) -> Result<(), ProviderError> {
        match self {
            Self::Casdoor(provider) => provider.set_password(link, password).await,
            Self::None => Err(Self::none()),
        }
    }
}

impl SocialProviders for ConfiguredProvider {
    async fn offered(&self) -> Vec<SocialProvider> {
        match self {
            Self::Casdoor(provider) => provider.offered().await,
            Self::None => Vec::new(),
        }
    }

    async fn address(&self, name: &str, proof: &Secret) -> Option<String> {
        match self {
            Self::Casdoor(provider) => provider.address(name, proof).await,
            Self::None => None,
        }
    }

    async fn identify(
        &self,
        answer: &SocialAnswer,
        proof: &Secret,
    ) -> Result<SocialIdentity, ProviderError> {
        match self {
            Self::Casdoor(provider) => provider.identify(answer, proof).await,
            Self::None => Err(Self::none()),
        }
    }
}
