//! Resume bounded context — domain layer.
//!
//! What the owner offers recruiters and clients. For now, whether they are
//! open to a new position and to a mission, and since when.

mod availability;
mod repository;

pub use availability::{Availability, AvailabilityKind, AvailabilityStatus, UnknownCode};
pub use repository::AvailabilityRepository;
