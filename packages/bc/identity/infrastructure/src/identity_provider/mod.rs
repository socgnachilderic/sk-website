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
    IdentityProvider, NewProviderUser, ProviderError, ProviderIdentity,
};
use identity_domain::access::{Identifier, ProviderLink};

/// The provider the configuration names, or none: the site's own mechanism
/// then works alone, as it does while a provider is away.
#[derive(Debug)]
pub enum ConfiguredProvider {
    Casdoor(Guarded<Casdoor>),
    None,
}

impl ConfiguredProvider {
    /// How long a provider that did not answer is left alone.
    pub const PAUSE: Duration = Duration::from_secs(30);

    pub fn casdoor(casdoor: Casdoor) -> Self {
        Self::Casdoor(Guarded::new(casdoor, Self::PAUSE))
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
