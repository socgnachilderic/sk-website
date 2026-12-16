use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::ValidationError;
use crate::error::non_empty;
use crate::value_objects::AccountId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PasskeyId(Uuid);

impl PasskeyId {
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

/// The name the owner gives a passkey, to tell their devices apart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasskeyName(String);

impl PasskeyName {
    const MAX_CHARS: usize = 60;

    /// # Errors
    ///
    /// [`ValidationError::Empty`] when nothing is left once trimmed. A long
    /// name is cut, not refused.
    pub fn new(value: &str) -> Result<Self, ValidationError> {
        let name = non_empty("passkey name", value)?;
        Ok(Self(name.chars().take(Self::MAX_CHARS).collect()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The public key and counters of a passkey, as the WebAuthn library wrote
/// them: opaque to the domain, only the adapter reads them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredCredential(pub String);

/// A passkey registered on an account: the device keeps the private key, the
/// website its public key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Passkey {
    pub id: PasskeyId,
    pub account: AccountId,
    /// The identifier the browser sends back when signing in with it.
    pub credential_id: Vec<u8>,
    pub name: PasskeyName,
    pub credential: StoredCredential,
    pub created_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_trimmed_cut_and_required() {
        assert_eq!(
            PasskeyName::new("  Phone ").map(|n| n.0),
            Ok("Phone".to_owned())
        );
        assert_eq!(
            PasskeyName::new(&"a".repeat(100)).map(|n| n.0.len()),
            Ok(60)
        );
        assert!(PasskeyName::new("   ").is_err());
    }
}
