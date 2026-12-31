use std::collections::BTreeSet;

use sk_kernel::{Grant, Language};

use crate::value_objects::{
    AccountId, Birthdate, DisplayName, Email, JobTitle, Location, PersonName, PhoneNumber,
};

/// Who is behind an account: a name and an email for everyone, the rest
/// only for whoever gave it (the owner, at setup). A recruiter invited by
/// the owner is known by name and email alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub name: PersonName,
    pub email: Email,
    pub phone_number: Option<PhoneNumber>,
    pub details: Option<PersonalDetails>,
}

/// What the owner tells about themselves at setup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonalDetails {
    pub job_title: JobTitle,
    pub birthdate: Birthdate,
    pub location: Location,
}

/// Someone known to the website. What they may do comes from their grants: an
/// account without any is a plain member. Two accounts are the same when they
/// share an identifier.
#[derive(Debug, Clone)]
pub struct Account {
    id: AccountId,
    profile: Profile,
    display_name: Option<DisplayName>,
    language: Language,
    grants: BTreeSet<Grant>,
}

impl Account {
    /// Registers a member, without any grant, with a fresh identifier.
    pub fn register(profile: Profile) -> Self {
        Self {
            id: AccountId::generate(),
            profile,
            display_name: None,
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

    /// Registers a recruiter the owner invites, known by name and email,
    /// spoken to in `language`.
    pub fn register_recruiter(name: PersonName, email: Email, language: Language) -> Self {
        let mut account = Self::register_member(name, email, language);
        account.grants.insert(Grant::Recruiter);
        account
    }

    /// Registers someone who follows a project for a client, known by name
    /// and email, spoken to in `language`.
    pub fn register_client(name: PersonName, email: Email, language: Language) -> Self {
        let mut account = Self::register_member(name, email, language);
        account.grants.insert(Grant::Client);
        account
    }

    /// Registers someone who asked for an account, known by name and email,
    /// spoken to in `language`: without any grant, a member.
    pub fn register_member(name: PersonName, email: Email, language: Language) -> Self {
        let mut account = Self::register(Profile {
            name,
            email,
            phone_number: None,
            details: None,
        });
        account.language = language;
        account
    }

    /// Adds a grant: a person keeps a single account whatever their roles.
    /// Answers whether the account did not hold it yet.
    pub fn grant(&mut self, grant: Grant) -> bool {
        self.grants.insert(grant)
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
            display_name: None,
            language,
            grants: grants.into_iter().collect(),
        }
    }

    /// The same account, appearing under `name` if there is one.
    #[must_use]
    pub fn appearing_as(mut self, name: Option<DisplayName>) -> Self {
        self.display_name = name;
        self
    }

    /// Its holder tells who they are, how they appear and what they read.
    pub fn describe(
        &mut self,
        name: PersonName,
        display_name: Option<DisplayName>,
        language: Language,
    ) {
        self.profile.name = name;
        self.display_name = display_name;
        self.language = language;
    }

    /// The name chosen to appear under, if any.
    pub fn display_name(&self) -> Option<&DisplayName> {
        self.display_name.as_ref()
    }

    /// The name others see.
    pub fn shown_name(&self) -> String {
        self.display_name.as_ref().map_or_else(
            || {
                let name = &self.profile.name;
                format!("{} {}", name.first_name(), name.last_name())
            },
            ToString::to_string,
        )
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

    pub fn holds(&self, grant: Grant) -> bool {
        self.grants.contains(&grant)
    }

    pub fn is_owner(&self) -> bool {
        self.holds(Grant::Owner)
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
            email: Email::parse("ada@example.com").expect("valid email"),
            phone_number: Some("+44 2079460000".parse().expect("valid phone number")),
            details: Some(PersonalDetails {
                job_title: JobTitle::new("Developer").expect("valid job title"),
                birthdate: "1815-12-10".parse().expect("valid birthdate"),
                location: Location::new("United Kingdom", "London").expect("valid location"),
            }),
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
    fn a_recruiter_is_known_by_name_and_email_and_can_hold_more_grants() {
        let mut recruiter = Account::register_recruiter(
            PersonName::new("Grace", "Hopper").expect("valid name"),
            Email::parse("grace@example.com").expect("valid email"),
            Language::English,
        );

        assert_eq!(recruiter.grants().collect::<Vec<_>>(), [Grant::Recruiter]);
        assert_eq!(recruiter.language(), Language::English);
        assert!(recruiter.profile().details.is_none());
        assert!(!recruiter.grant(Grant::Recruiter));
    }

    #[test]
    fn a_member_appears_under_the_name_they_choose() {
        let mut member = Account::register_member(
            PersonName::new("Grace", "Hopper").expect("valid name"),
            Email::parse("grace@example.com").expect("valid email"),
            Language::English,
        );
        assert_eq!(member.grants().count(), 0);
        assert_eq!(member.shown_name(), "Grace Hopper");

        member.describe(
            PersonName::new("Grace", "Murray").expect("valid name"),
            Some(DisplayName::new("Amazing Grace").expect("valid name")),
            Language::French,
        );

        assert_eq!(member.shown_name(), "Amazing Grace");
        assert_eq!(member.profile().name.last_name(), "Murray");
        assert_eq!(member.language(), Language::French);
    }

    #[test]
    fn accounts_are_equal_when_they_share_an_identifier() {
        let account = Account::register(profile());
        let same_id = Account::restore(account.id(), profile(), Language::English, [Grant::Owner]);

        assert_eq!(account, same_id);
        assert_ne!(account, Account::register(profile()));
    }
}
