use std::future::Future;

use sk_kernel::RepositoryError;

use crate::Availability;

/// Persistence port for the owner's [`Availability`].
pub trait AvailabilityRepository: Send + Sync {
    /// Every availability stated so far, in the order of their kinds.
    fn all(&self) -> impl Future<Output = Result<Vec<Availability>, RepositoryError>> + Send;

    /// Replaces the availability of its kind.
    fn save(
        &self,
        availability: &Availability,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;
}
