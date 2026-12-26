//! Resume bounded context — application layer.
//!
//! Visitors read the owner's availability, profile and résumé; only the
//! owner states the availability, edits the catalogue and prepares
//! presentations (the grant is checked here, not only in the interface). The
//! catalogue may also be imported from content files.

mod availability;
pub mod catalogue;
pub mod presentation;
pub mod sent;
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
    Typeset(#[from] sent::TypesetError),

    #[error(transparent)]
    Validation(#[from] resume_domain::ValidationError),

    #[error("the skill group `{slug}` comes twice")]
    DuplicateGroup { slug: String },

    #[error("the catalogue item `{slug}` comes twice")]
    DuplicateItem { slug: String },

    #[error("the skill `{skill}` is in the unknown group `{group}`")]
    UnknownGroup { skill: String, group: String },

    #[error("nothing in the catalogue has the name `{slug}`")]
    UnknownEntry { slug: String },

    #[error("the presentation “{presentation}” uses it: change the presentation first")]
    EntryInUse { presentation: String },

    #[error("skills are still in the group: move them first")]
    GroupInUse,

    #[error("a name needs a letter or a digit")]
    Nameless,

    #[error("no presentation has this identifier")]
    PresentationNotFound,

    #[error("`{slug}` is neither a catalogue item nor a published project")]
    UnknownSubject { slug: String },

    #[error("the catalogue item `{slug}` is not told from the angle `{angle}`")]
    UnknownAngle { slug: String, angle: String },

    #[error(transparent)]
    Repository(#[from] RepositoryError),
}
