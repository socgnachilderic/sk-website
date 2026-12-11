//! Test doubles shared by the use case tests.

#![allow(
    clippy::unused_async_trait_impl,
    reason = "the repository port is asynchronous; the in-memory double has nothing to await"
)]

use std::sync::{Mutex, MutexGuard};

use identity_domain::value_objects::{Email, JobTitle, Location, PersonName};
use identity_domain::{User, UserProfile, UserRepository};
use sk_kernel::RepositoryError;

/// Keeps users in memory; enough to exercise the use cases without a database.
#[derive(Debug, Default)]
pub(crate) struct InMemoryUserRepository {
    users: Mutex<Vec<User>>,
}

impl InMemoryUserRepository {
    pub(crate) fn with(users: Vec<User>) -> Self {
        Self {
            users: Mutex::new(users),
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.users().len()
    }

    fn users(&self) -> MutexGuard<'_, Vec<User>> {
        // A poisoned lock only means another test thread panicked.
        self.users
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl UserRepository for InMemoryUserRepository {
    async fn insert(&self, user: &User) -> Result<(), RepositoryError> {
        self.users().push(user.clone());
        Ok(())
    }

    async fn find_superuser(&self) -> Result<Option<User>, RepositoryError> {
        Ok(self
            .users()
            .iter()
            .find(|user| user.is_superuser())
            .cloned())
    }

    async fn find_by_email(&self, email: &Email) -> Result<Option<User>, RepositoryError> {
        Ok(self
            .users()
            .iter()
            .find(|user| &user.profile().email == email)
            .cloned())
    }
}

/// A valid profile whose only distinguishing field is the email address.
pub(crate) fn profile(email: &str) -> UserProfile {
    UserProfile {
        name: PersonName::new("Ada", "Lovelace").expect("valid name"),
        job_title: JobTitle::new("Developer").expect("valid job title"),
        birthdate: "1815-12-10".parse().expect("valid birthdate"),
        email: Email::parse(email).expect("valid email"),
        phone_number: "+44 2079460000".parse().expect("valid phone number"),
        location: Location::new("United Kingdom", "London").expect("valid location"),
    }
}
