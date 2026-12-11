use crate::value_objects::{Birthdate, Email, JobTitle, Location, PersonName, PhoneNumber, UserId};

/// What a user may do on the website.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// The owner of the website. There is at most one.
    Superuser,
    Member,
}

/// Personal information describing a user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserProfile {
    pub name: PersonName,
    pub job_title: JobTitle,
    pub birthdate: Birthdate,
    pub email: Email,
    pub phone_number: PhoneNumber,
    pub location: Location,
}

/// A registered user. Two users are the same when they share an identifier.
#[derive(Debug, Clone)]
pub struct User {
    id: UserId,
    profile: UserProfile,
    role: Role,
}

impl User {
    /// Registers a new member with a freshly generated identifier.
    pub fn register(profile: UserProfile) -> Self {
        Self {
            id: UserId::generate(),
            profile,
            role: Role::Member,
        }
    }

    /// Registers the owner of the website with a freshly generated identifier.
    pub fn register_superuser(profile: UserProfile) -> Self {
        Self {
            role: Role::Superuser,
            ..Self::register(profile)
        }
    }

    /// Rebuilds a user already known to the system, e.g. read from storage.
    pub fn restore(id: UserId, profile: UserProfile, role: Role) -> Self {
        Self { id, profile, role }
    }

    pub fn id(&self) -> UserId {
        self.id
    }

    pub fn profile(&self) -> &UserProfile {
        &self.profile
    }

    pub fn role(&self) -> Role {
        self.role
    }

    pub fn is_superuser(&self) -> bool {
        self.role == Role::Superuser
    }
}

impl PartialEq for User {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for User {}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile() -> UserProfile {
        UserProfile {
            name: PersonName::new("Ada", "Lovelace").expect("valid name"),
            job_title: JobTitle::new("Developer").expect("valid job title"),
            birthdate: "1815-12-10".parse().expect("valid birthdate"),
            email: Email::parse("ada@example.com").expect("valid email"),
            phone_number: "+44 2079460000".parse().expect("valid phone number"),
            location: Location::new("United Kingdom", "London").expect("valid location"),
        }
    }

    #[test]
    fn a_registered_user_is_a_member() {
        let user = User::register(profile());

        assert_eq!(user.role(), Role::Member);
        assert!(!user.is_superuser());
    }

    #[test]
    fn a_registered_superuser_is_a_superuser() {
        assert!(User::register_superuser(profile()).is_superuser());
    }

    #[test]
    fn users_are_equal_when_they_share_an_identifier() {
        let user = User::register(profile());
        let same_id = User::restore(user.id(), profile(), Role::Superuser);

        assert_eq!(user, same_id);
        assert_ne!(user, User::register(profile()));
    }
}
