//! Ports of the application layer other than storage.

use identity_domain::Account;
use identity_domain::access::{Passkey, PasskeyId, StoredCredential};
use identity_domain::value_objects::AccountId;
use uuid::Uuid;

/// One WebAuthn exchange in progress: the browser signs the challenge, then
/// sends the answer back with this identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CeremonyId(pub Uuid);

impl std::fmt::Display for CeremonyId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl std::str::FromStr for CeremonyId {
    type Err = CeremonyError;

    /// Reads the identifier a browser sends back; anything else names no
    /// exchange.
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Uuid::parse_str(value)
            .map(Self)
            .map_err(|_| CeremonyError::Unknown)
    }
}

/// What the browser needs to create or use a passkey.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Challenge {
    pub ceremony: CeremonyId,
    /// The WebAuthn options, as JSON, for `navigator.credentials`.
    pub options: String,
}

/// A passkey the browser just created, verified.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewCredential {
    pub credential_id: Vec<u8>,
    pub credential: StoredCredential,
}

/// The passkey a browser signed in with, verified, and its new counters when
/// they moved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsedPasskey {
    pub passkey: PasskeyId,
    pub updated: Option<StoredCredential>,
}

/// Why a WebAuthn exchange failed. The details go to the log only.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CeremonyError {
    #[error("no exchange in progress under this identifier, or it expired")]
    Unknown,
    #[error("too many exchanges in progress")]
    Busy,
    #[error("the browser's answer does not verify: {0}")]
    Rejected(String),
}

/// Creates passkeys and checks signatures: the WebAuthn protocol, behind a
/// port so the use cases can be tested without a browser. The adapter keeps
/// each exchange in progress until it is finished or expires.
pub trait PasskeyCeremony: Send + Sync {
    /// # Errors
    ///
    /// [`CeremonyError`] when no exchange can start.
    fn start_registration(
        &self,
        account: &Account,
        existing: &[Passkey],
    ) -> Result<Challenge, CeremonyError>;

    /// # Errors
    ///
    /// [`CeremonyError`] when the exchange is unknown, was started for another
    /// account, or the answer does not verify.
    fn finish_registration(
        &self,
        ceremony: CeremonyId,
        account: AccountId,
        response: &str,
    ) -> Result<NewCredential, CeremonyError>;

    /// # Errors
    ///
    /// [`CeremonyError`] when no exchange can start.
    fn start_authentication(&self, passkeys: &[Passkey]) -> Result<Challenge, CeremonyError>;

    /// # Errors
    ///
    /// [`CeremonyError`] when the exchange is unknown or the signature does not
    /// verify against one of `passkeys`.
    fn finish_authentication(
        &self,
        ceremony: CeremonyId,
        response: &str,
        passkeys: &[Passkey],
    ) -> Result<UsedPasskey, CeremonyError>;
}
