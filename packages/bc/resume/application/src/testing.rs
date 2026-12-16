//! Test doubles shared by the use case tests.

#![allow(
    clippy::unused_async_trait_impl,
    reason = "the repository port is asynchronous; the in-memory double has nothing to await"
)]

use std::sync::Mutex;

use resume_domain::{Availability, AvailabilityRepository};
use sk_kernel::RepositoryError;

#[derive(Debug, Default)]
pub(crate) struct InMemoryAvailabilityRepository {
    availabilities: Mutex<Vec<Availability>>,
}

impl InMemoryAvailabilityRepository {
    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<Availability>> {
        // A poisoned lock only means another test thread panicked.
        self.availabilities
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl AvailabilityRepository for InMemoryAvailabilityRepository {
    async fn all(&self) -> Result<Vec<Availability>, RepositoryError> {
        Ok(self.lock().clone())
    }

    async fn save(&self, availability: &Availability) -> Result<(), RepositoryError> {
        let mut availabilities = self.lock();
        availabilities.retain(|stored| stored.kind != availability.kind);
        availabilities.push(availability.clone());
        Ok(())
    }
}
