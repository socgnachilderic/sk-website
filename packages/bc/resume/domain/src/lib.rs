//! Resume bounded context — domain layer.
//!
//! What the owner offers recruiters and clients: whether they are open to a
//! new position or a mission, their professional profile, and the catalogue
//! of their career (experiences, education, skills, certifications), each
//! entered once and told from several angles.

mod availability;
mod catalogue;
mod error;
mod profile;
mod repository;
mod skill_group;

pub use availability::{Availability, AvailabilityKind, AvailabilityStatus, UnknownCode};
pub use catalogue::{Angle, AngleText, CatalogueItem, ItemFacts, ItemKind, ItemText};
pub use error::ValidationError;
pub use profile::{OwnerProfile, ProfileText};
pub use repository::{AvailabilityRepository, CatalogueRepository};
pub use skill_group::SkillGroup;
