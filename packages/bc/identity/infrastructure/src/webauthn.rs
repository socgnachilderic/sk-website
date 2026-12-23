//! The [`PasskeyCeremony`] port on top of `webauthn-rs`.
//!
//! The state of each exchange in progress stays in this process: the website
//! runs as a single instance, and an exchange lasts a few seconds. Their
//! number is capped, since anyone may start signing in.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use identity_application::ports::{
    CeremonyError, CeremonyId, Challenge, NewCredential, PasskeyCeremony, UsedPasskey,
};
use identity_domain::Account;
use identity_domain::access::{Passkey, StoredCredential};
use identity_domain::value_objects::AccountId;
use uuid::Uuid;
use webauthn_rs::prelude::{
    Passkey as WebauthnPasskey, PasskeyAuthentication, PasskeyRegistration, PublicKeyCredential,
    RegisterPublicKeyCredential, Url,
};
use webauthn_rs::{Webauthn, WebauthnBuilder};

/// How long a browser has to answer a challenge.
const EXCHANGE_LIFETIME: Duration = Duration::from_mins(5);
/// Exchanges kept at once; past that, new ones are refused until some expire.
const MAX_EXCHANGES: usize = 256;

/// The website's origin cannot identify it to authenticators.
#[derive(Debug, thiserror::Error)]
#[error(
    "`{origin}` cannot identify the website to passkeys ({reason}): use a domain name, such as http://localhost:3100 in development"
)]
pub struct InvalidRelyingParty {
    origin: String,
    reason: String,
}

#[derive(Debug)]
enum Exchange {
    Registration(AccountId, Box<PasskeyRegistration>),
    Authentication(Box<PasskeyAuthentication>),
}

#[derive(Debug)]
pub struct WebauthnCeremony {
    webauthn: Webauthn,
    exchanges: Mutex<HashMap<Uuid, (Instant, Exchange)>>,
}

impl WebauthnCeremony {
    /// For the website at `origin` (scheme and host, such as
    /// `https://example.com`), named `name` in the browser's prompts.
    ///
    /// # Errors
    ///
    /// [`InvalidRelyingParty`] when `origin` is not a URL with a domain name:
    /// WebAuthn refuses IP addresses.
    pub fn new(origin: &str, name: &str) -> Result<Self, InvalidRelyingParty> {
        let invalid = |reason: &dyn std::fmt::Display| InvalidRelyingParty {
            origin: origin.to_owned(),
            reason: reason.to_string(),
        };
        let url = Url::parse(origin).map_err(|error| invalid(&error))?;
        let domain = url
            .domain()
            .ok_or_else(|| invalid(&"no domain name"))?
            .to_owned();
        let webauthn = WebauthnBuilder::new(&domain, &url)
            .and_then(|builder| builder.rp_name(name).build())
            .map_err(|error| invalid(&error))?;
        Ok(Self {
            webauthn,
            exchanges: Mutex::new(HashMap::new()),
        })
    }

    fn exchanges(&self) -> MutexGuard<'_, HashMap<Uuid, (Instant, Exchange)>> {
        // The map stays consistent even if a holder panicked.
        self.exchanges
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn keep(&self, exchange: Exchange) -> Result<CeremonyId, CeremonyError> {
        let mut exchanges = self.exchanges();
        let now = Instant::now();
        exchanges.retain(|_, (started, _)| now.duration_since(*started) < EXCHANGE_LIFETIME);

        if exchanges.len() >= MAX_EXCHANGES {
            return Err(CeremonyError::Busy);
        }

        let id = Uuid::new_v4();
        exchanges.insert(id, (now, exchange));
        Ok(CeremonyId(id))
    }

    fn take(&self, ceremony: CeremonyId) -> Result<Exchange, CeremonyError> {
        match self.exchanges().remove(&ceremony.0) {
            Some((started, exchange)) if started.elapsed() < EXCHANGE_LIFETIME => Ok(exchange),
            _ => Err(CeremonyError::Unknown),
        }
    }
}

fn rejected(error: impl std::fmt::Display) -> CeremonyError {
    CeremonyError::Rejected(error.to_string())
}

fn read(passkey: &Passkey) -> Result<WebauthnPasskey, CeremonyError> {
    serde_json::from_str(&passkey.credential.0).map_err(rejected)
}

fn write(passkey: &WebauthnPasskey) -> Result<StoredCredential, CeremonyError> {
    serde_json::to_string(passkey)
        .map(StoredCredential)
        .map_err(rejected)
}

impl PasskeyCeremony for WebauthnCeremony {
    fn start_registration(
        &self,
        account: &Account,
        existing: &[Passkey],
    ) -> Result<Challenge, CeremonyError> {
        // The browser refuses to create a second passkey on the same device.
        let exclude = existing
            .iter()
            .map(|passkey| read(passkey).map(|passkey| passkey.cred_id().clone()))
            .collect::<Result<Vec<_>, _>>()?;
        let profile = account.profile();
        let (options, state) = self
            .webauthn
            .start_passkey_registration(
                *account.id().as_uuid(),
                profile.email.as_str(),
                &format!("{} {}", profile.name.first_name(), profile.name.last_name()),
                Some(exclude),
            )
            .map_err(rejected)?;
        let ceremony = self.keep(Exchange::Registration(account.id(), Box::new(state)))?;
        Ok(Challenge {
            ceremony,
            options: serde_json::to_string(&options).map_err(rejected)?,
        })
    }

    fn finish_registration(
        &self,
        ceremony: CeremonyId,
        account: AccountId,
        response: &str,
    ) -> Result<NewCredential, CeremonyError> {
        let Exchange::Registration(started_for, state) = self.take(ceremony)? else {
            return Err(CeremonyError::Unknown);
        };

        if started_for != account {
            return Err(CeremonyError::Unknown);
        }

        let response: RegisterPublicKeyCredential =
            serde_json::from_str(response).map_err(rejected)?;
        let passkey = self
            .webauthn
            .finish_passkey_registration(&response, &state)
            .map_err(rejected)?;
        Ok(NewCredential {
            credential_id: passkey.cred_id().clone(),
            credential: write(&passkey)?,
        })
    }

    fn start_authentication(&self, passkeys: &[Passkey]) -> Result<Challenge, CeremonyError> {
        let passkeys = passkeys.iter().map(read).collect::<Result<Vec<_>, _>>()?;
        let (options, state) = self
            .webauthn
            .start_passkey_authentication(&passkeys)
            .map_err(rejected)?;
        let ceremony = self.keep(Exchange::Authentication(Box::new(state)))?;
        Ok(Challenge {
            ceremony,
            options: serde_json::to_string(&options).map_err(rejected)?,
        })
    }

    fn finish_authentication(
        &self,
        ceremony: CeremonyId,
        response: &str,
        passkeys: &[Passkey],
    ) -> Result<UsedPasskey, CeremonyError> {
        let Exchange::Authentication(state) = self.take(ceremony)? else {
            return Err(CeremonyError::Unknown);
        };

        let response: PublicKeyCredential = serde_json::from_str(response).map_err(rejected)?;
        let result = self
            .webauthn
            .finish_passkey_authentication(&response, &state)
            .map_err(rejected)?;
        let used = passkeys
            .iter()
            .find(|passkey| passkey.credential_id.as_slice() == result.cred_id().as_slice())
            .ok_or_else(|| rejected("signed with a passkey the website does not know"))?;
        let mut stored = read(used)?;

        let updated = match stored.update_credential(&result) {
            Some(true) => Some(write(&stored)?),
            _ => None,
        };

        Ok(UsedPasskey {
            passkey: used.id,
            updated,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needs_a_domain_name() {
        assert!(WebauthnCeremony::new("http://localhost:3100", "Site").is_ok());
        assert!(WebauthnCeremony::new("https://example.com", "Site").is_ok());
        assert!(WebauthnCeremony::new("http://127.0.0.1:3100", "Site").is_err());
    }

    #[test]
    fn an_unknown_exchange_is_refused() {
        let ceremony =
            WebauthnCeremony::new("http://localhost:3100", "Site").expect("valid origin");

        let result = ceremony.finish_authentication(CeremonyId(Uuid::new_v4()), "{}", &[]);

        assert_eq!(result, Err(CeremonyError::Unknown));
    }
}
