//! The identity provider that checks passwords and codes first, read from
//! the environment. Without one, the site signs in alone.

use super::SiteConfig;
use identity_infrastructure::identity_provider::{
    Casdoor, CasdoorSettings, ConfiguredProvider, InvalidCasdoor,
};

/// Where the identity provider sends the browser back.
pub(super) const CALLBACK_PATH: &str = "/auth/callback";

/// Why the identity provider settings are invalid.
#[derive(Debug, thiserror::Error)]
pub enum InvalidProvider {
    #[error("IDP_TYPE `{0}` is not supported: only `casdoor` is")]
    Unsupported(String),
    #[error("IDP_TYPE is `casdoor` but {0} is not set")]
    Missing(&'static str),
    #[error(transparent)]
    Casdoor(#[from] InvalidCasdoor),
}

/// Reads `IDP_TYPE` (`casdoor`, or unset for none) and, for Casdoor,
/// `IDP_ISSUER`, `IDP_CLIENT_ID`, `IDP_CLIENT_SECRET`, `IDP_ORGANIZATION`,
/// `IDP_APPLICATION` and `IDP_CALLBACK_URL`. People who sign in there with
/// Google or GitHub come back to `/auth/callback` on `site`.
///
/// # Errors
///
/// [`InvalidProvider`] when the type is unknown or a setting is missing.
pub fn identity_provider_from_env(
    site: &SiteConfig,
) -> Result<ConfiguredProvider, InvalidProvider> {
    identity_provider(site, |name| {
        std::env::var(name)
            .ok()
            .filter(|value| !value.trim().is_empty())
    })
}

fn identity_provider(
    site: &SiteConfig,
    variable: impl Fn(&'static str) -> Option<String>,
) -> Result<ConfiguredProvider, InvalidProvider> {
    let Some(kind) = variable("IDP_TYPE") else {
        tracing::info!("IDP_TYPE is not set: the site signs in alone");
        return Ok(ConfiguredProvider::None);
    };

    if !kind.eq_ignore_ascii_case("casdoor") {
        return Err(InvalidProvider::Unsupported(kind));
    }

    let required = |name| variable(name).ok_or(InvalidProvider::Missing(name));
    let settings = CasdoorSettings {
        endpoint: required("IDP_ISSUER")?,
        client_id: required("IDP_CLIENT_ID")?,
        client_secret: required("IDP_CLIENT_SECRET")?,
        organization: required("IDP_ORGANIZATION")?,
        application: required("IDP_APPLICATION")?,
        redirect_uri: required("IDP_CALLBACK_URL")?,
        return_to: format!("{}{CALLBACK_PATH}", site.origin()),
    };
    tracing::info!(issuer = %settings.endpoint, "passwords and codes are checked by Casdoor first");
    Ok(ConfiguredProvider::casdoor(Casdoor::new(settings)?))
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn read(pairs: &[(&'static str, &str)]) -> Result<ConfiguredProvider, InvalidProvider> {
        let values: HashMap<_, _> = pairs.iter().copied().collect();
        let site = SiteConfig::new("https://example.com").expect("valid origin");
        identity_provider(&site, |name| {
            values.get(name).map(|value| (*value).to_owned())
        })
    }

    #[test]
    fn without_a_provider_the_site_signs_in_alone() {
        assert!(matches!(read(&[]), Ok(ConfiguredProvider::None)));
    }

    #[test]
    fn casdoor_needs_every_setting() {
        let complete = [
            ("IDP_TYPE", "casdoor"),
            ("IDP_ISSUER", "https://auth.example.com"),
            ("IDP_CLIENT_ID", "id"),
            ("IDP_CLIENT_SECRET", "secret"),
            ("IDP_ORGANIZATION", "people"),
            ("IDP_APPLICATION", "site"),
            ("IDP_CALLBACK_URL", "http://localhost:3100/callback"),
        ];

        assert!(matches!(
            read(&complete),
            Ok(ConfiguredProvider::Casdoor(_))
        ));
        assert!(matches!(
            read(&complete[..6]),
            Err(InvalidProvider::Missing("IDP_CALLBACK_URL"))
        ));
        assert!(matches!(
            read(&[("IDP_TYPE", "keycloak")]),
            Err(InvalidProvider::Unsupported(_))
        ));
    }
}
