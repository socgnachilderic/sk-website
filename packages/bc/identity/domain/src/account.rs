use std::collections::BTreeSet;

use sk_kernel::{Grant, Language};

use crate::value_objects::{
    AccountId, Birthdate, Email, JobTitle, Location, PersonName, PhoneNumber,
};

/// Personal information describing the person behind an account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub name: PersonName,
    pub job_title: JobTitle,
    pub birthdate: Birthdate,
    pub email: Email,
    pub phone_number: PhoneNumber,
    pub location: Location,
}

/// Someone known to the website. What they may do comes from their grants: an
/// account without any is a plain member. Two accounts are the same when they
/// share an identifier.
#[derive(Debug, Clone)]
pub struct Account {
    id: AccountId,
    profile: Profile,
    language: Language,
    grants: BTreeSet<Grant>,
}

impl Account {
    /// Registers a member, without any grant, with a fresh identifier.
    pub fn register(profile: Profile) -> Self {
        Self {
            id: AccountId::generate(),
            profile,
            language: Language::French,
            grants: BTreeSet::new(),
        }
    }

    /// Registers the owner of the website, with a fresh identifier.
    pub fn register_owner(profile: Profile) -> Self {
        let mut account = Self::register(profile);
        account.grants.insert(Grant::Owner);
        account
    }

    /// Rebuilds an account already known to the system, e.g. read from storage.
    pub fn restore(
        id: AccountId,
        profile: Profile,
        language: Language,
        grants: impl IntoIterator<Item = Grant>,
    ) -> Self {
        Self {
            id,
            profile,
            language,
            grants: grants.into_iter().collect(),
        }
    }

    pub fn id(&self) -> AccountId {
        self.id
    }

    pub fn profile(&self) -> &Profile {
        &self.profile
    }

    /// The language the website speaks to this account in, e.g. after a link
    /// sent without a language.
    pub fn language(&self) -> Language {
        self.language
    }

    pub fn grants(&self) -> impl Iterator<Item = Grant> + '_ {
        self.grants.iter().copied()
    }

    pub fn is_owner(&self) -> bool {
        self.grants.contains(&Grant::Owner)
    }
}

impl PartialEq for Account {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for Account {}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile() -> Profile {
        Profile {
            name: PersonName::new("Ada", "Lovelace").expect("valid name"),
            job_title: JobTitle::new("Developer").expect("valid job title"),
            birthdate: "1815-12-10".parse().expect("valid birthdate"),
            email: Email::parse("ada@example.com").expect("valid email"),
            phone_number: "+44 2079460000".parse().expect("valid phone number"),
            location: Location::new("United Kingdom", "London").expect("valid location"),
        }
    }

    #[test]
    fn a_registered_account_has_no_grant() {
        let account = Account::register(profile());

        assert_eq!(account.grants().count(), 0);
        assert!(!account.is_owner());
    }

    #[test]
    fn the_owner_holds_the_owner_grant() {
        let owner = Account::register_owner(profile());

        assert!(owner.is_owner());
        assert_eq!(owner.grants().collect::<Vec<_>>(), [Grant::Owner]);
    }

    #[test]
    fn accounts_are_equal_when_they_share_an_identifier() {
        let account = Account::register(profile());
        let same_id = Account::restore(account.id(), profile(), Language::English, [Grant::Owner]);

        assert_eq!(account, same_id);
        assert_ne!(account, Account::register(profile()));
    }
}
