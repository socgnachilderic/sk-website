//! Client bounded context — domain layer.
//!
//! A prospect asks for a project; the owner accepts, which opens a space for
//! an organisation and its people, or declines. A project done for them is
//! followed phase by phase, each closed by the client's approval. Pure
//! rules, no I/O.

mod board;
mod error;
mod organisation;
mod person;
mod project;
mod repository;
mod request;

pub use board::{Board, Column, Task, TaskId, UnknownColumn};
pub use error::ValidationError;
pub use organisation::{Member, Organisation, OrganisationId};
pub use person::Person;
pub use project::{
    Author, Deliverable, Event, EventKind, Note, Phase, Project, ProjectId, Stage, Standing,
    UnknownPhase,
};
pub use repository::{
    BoardRepository, ContactRequestRepository, OrganisationRepository, ProjectRepository, Saved,
};
pub use request::{ContactRequest, ContactRequestRecord, Need, RequestId, RequestState};
