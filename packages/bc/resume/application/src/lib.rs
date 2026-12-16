//! Resume bounded context — application layer.
//!
//! Visitors read the owner's availability; only the owner states it. The
//! grant is checked here, not only in the interface.

mod availability;
#[cfg(test)]
mod testing;

use sk_kernel::{AccessDenied, RepositoryError};

pub use availability::{
    AvailabilityDto, GetAvailabilities, GetAvailabilitiesHandler, StateAvailability,
    StateAvailabilityHandler,
};

/// Why a resume use case could not complete.
#[derive(Debug, thiserror::Error)]
pub enum ResumeError {
    #[error(transparent)]
    Invalid(#[from] resume_domain::UnknownCode),

    #[error(transparent)]
    AccessDenied(#[from] AccessDenied),

    #[error(transparent)]
    Repository(#[from] RepositoryError),
}
