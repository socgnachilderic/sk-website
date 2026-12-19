//! Resume bounded context — domain layer.
//!
//! What the owner offers recruiters and clients: whether they are open to a
//! new position or a mission, their professional profile, and the catalogue
//! of their career (experiences, education, skills, certifications), each
//! entered once and told from several angles, and the presentations that
//! pick from it for one application.

mod availability;
mod catalogue;
mod error;
mod presentation;
mod profile;
mod reading;
mod repository;
mod skill_group;
mod snapshot;

pub use availability::{Availability, AvailabilityKind, AvailabilityStatus, UnknownCode};
pub use catalogue::{Angle, AngleText, CatalogueItem, ItemFacts, ItemKind, ItemText};
pub use error::ValidationError;
pub use presentation::{Presentation, PresentationId, Selection, Subject, Telling};
pub use profile::{OwnerProfile, ProfileText};
pub use reading::{MOST_SECONDS_PER_REPORT, ReadingEvent, ReadingSpot, SpotReading, UnknownSpot};
pub use repository::{
    AvailabilityRepository, CatalogueRepository, PresentationRepository, SnapshotRepository,
};
pub use skill_group::SkillGroup;
pub use snapshot::{
    DownloadEvent, PresentationSnapshot, SentItem, SentProfile, SentProject, SentSection,
    SnapshotContent, SnapshotId, ViewEvent,
};
