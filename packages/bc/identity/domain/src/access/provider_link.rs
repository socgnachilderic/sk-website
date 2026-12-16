use crate::error::{ValidationError, non_empty};
use crate::value_objects::AccountId;

/// Ties an account to its identity at an outside identity provider, such as
/// Casdoor. The provider is only a name: replacing it means linking the
/// accounts again under another name, nothing in the domain changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderLink {
    account: AccountId,
    provider: String,
    subject: String,
    username: String,
}

impl ProviderLink {
    /// # Errors
    ///
    /// [`ValidationError::Empty`] when the provider, the subject or the
    /// username is blank.
    pub fn new(
        account: AccountId,
        provider: &str,
        subject: &str,
        username: &str,
    ) -> Result<Self, ValidationError> {
        Ok(Self {
            account,
            provider: non_empty("provider", provider)?,
            subject: non_empty("subject", subject)?,
            username: non_empty("username", username)?,
        })
    }

    pub fn account(&self) -> AccountId {
        self.account
    }

    /// The provider's name, as the adapter calls itself (`casdoor`).
    pub fn provider(&self) -> &str {
        &self.provider
    }

    /// The provider's stable identifier of the user (its `sub` claim).
    pub fn subject(&self) -> &str {
        &self.subject
    }

    /// The name the provider knows the user by, for its own API.
    pub fn username(&self) -> &str {
        &self.username
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_of_a_link_is_required() {
        let account = AccountId::generate();

        assert!(ProviderLink::new(account, "casdoor", "a1b2", "ada").is_ok());
        assert_eq!(
            ProviderLink::new(account, "casdoor", " ", "ada"),
            Err(ValidationError::Empty { field: "subject" })
        );
        assert_eq!(
            ProviderLink::new(account, "", "a1b2", "ada"),
            Err(ValidationError::Empty { field: "provider" })
        );
    }
}
