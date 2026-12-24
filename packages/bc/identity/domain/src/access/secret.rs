use std::fmt;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use sha2::{Digest, Sha256};

use crate::ValidationError;

/// Random bytes in a secret: 256 bits, beyond any guessing.
const SECRET_BYTES: usize = 32;

/// A secret handed to someone once, in a cookie or a link, and never stored:
/// the website keeps its [`SecretHash`] only.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    /// A fresh secret from the operating system's random source.
    ///
    /// # Panics
    ///
    /// When the operating system has no random source: the website cannot
    /// run safely without one.
    pub fn generate() -> Self {
        let mut bytes = [0_u8; SECRET_BYTES];
        getrandom::fill(&mut bytes).expect("the operating system provides random bytes");
        Self(URL_SAFE_NO_PAD.encode(bytes))
    }

    /// Reads a secret sent back by a browser.
    ///
    /// # Errors
    ///
    /// [`ValidationError::InvalidSecret`] when `value` cannot be one of ours.
    pub fn parse(value: &str) -> Result<Self, ValidationError> {
        let decoded = URL_SAFE_NO_PAD.decode(value.trim());

        match decoded {
            Ok(bytes) if bytes.len() == SECRET_BYTES => Ok(Self(value.trim().to_owned())),
            _ => Err(ValidationError::InvalidSecret),
        }
    }

    pub fn expose(&self) -> &str {
        &self.0
    }

    pub fn hash(&self) -> SecretHash {
        SecretHash::of(self.0.as_bytes())
    }
}

/// Never print a secret, not even in a log.
impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(…)")
    }
}

/// The SHA-256 of a secret, as stored. The secrets are random and long, so a
/// plain hash is enough: there is no dictionary to try.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SecretHash([u8; 32]);

impl SecretHash {
    pub fn of(bytes: &[u8]) -> Self {
        Self(Sha256::digest(bytes).into())
    }

    /// Rebuilds a hash read from storage.
    ///
    /// # Errors
    ///
    /// [`ValidationError::InvalidSecret`] when `bytes` is not a SHA-256.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, ValidationError> {
        bytes
            .try_into()
            .map(Self)
            .map_err(|_| ValidationError::InvalidSecret)
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_secrets_differ_and_read_back() {
        let secret = Secret::generate();

        assert_ne!(secret, Secret::generate());
        assert_eq!(Secret::parse(secret.expose()), Ok(secret));
    }

    #[test]
    fn rejects_what_cannot_be_a_secret() {
        for value in [
            "",
            "short",
            "not base64 at all, but long enough to be one!!",
        ] {
            assert!(Secret::parse(value).is_err(), "{value}");
        }
    }

    #[test]
    fn the_hash_depends_on_the_secret_only() {
        let secret = Secret::generate();

        assert_eq!(secret.hash(), secret.clone().hash());
        assert_ne!(secret.hash(), Secret::generate().hash());
        assert_eq!(
            SecretHash::from_bytes(secret.hash().as_bytes()),
            Ok(secret.hash())
        );
    }

    #[test]
    fn debug_hides_the_secret() {
        let secret = Secret::generate();

        assert!(!format!("{secret:?}").contains(secret.expose()));
    }
}
