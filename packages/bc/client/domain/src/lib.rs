//! Client bounded context — domain layer.
//!
//! A prospect asks for a project; the owner accepts, which opens a space for
//! an organisation and its people, or declines. Pure rules, no I/O.

mod error;
mod organisation;
mod person;
mod repository;
mod request;

pub use error::ValidationError;
pub use organisation::{Member, Organisation, OrganisationId};
pub use person::Person;
pub use repository::{ContactRequestRepository, OrganisationRepository};
pub use request::{ContactRequest, ContactRequestRecord, Need, RequestId, RequestState};
