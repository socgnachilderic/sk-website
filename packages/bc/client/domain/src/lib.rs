//! Client bounded context — domain layer.
//!
//! A prospect asks for a project; the owner accepts, which opens a space for
//! an organisation and its people, or declines. A project done for them is
//! followed phase by phase, each closed by the client's approval, and talked
//! over in its thread. Pure
//! rules, no I/O.

mod board;
mod document;
mod error;
mod feedback;
mod message;
mod news;
mod organisation;
mod person;
mod project;
mod repository;
mod request;
mod story;

pub use board::{Board, Column, Task, TaskId, UnknownColumn};
pub use document::{Document, DocumentId, FileFormat, SentFile, Version};
pub use error::ValidationError;
pub use feedback::{Agreement, Feedback, FeedbackAuthor, FeedbackId, FeedbackRecord};
pub use message::{Message, MessageId};
pub use news::{Digest, Following, News, NewsTopic, Reader, What};
pub use organisation::{Member, Organisation, OrganisationId};
pub use person::Person;
pub use project::{
    Author, Deliverable, Event, EventKind, Note, Phase, Project, ProjectId, Stage, Standing,
    UnknownPhase,
};
pub use repository::{
    ActivityRepository, BoardRepository, ContactRequestRepository, DocumentRepository,
    FeedbackRepository, FollowingRepository, MessageRepository, OrganisationRepository,
    ProjectRepository, Saved,
};
pub use request::{ContactRequest, ContactRequestRecord, Need, RequestId, RequestState};
pub use story::{KeptPrivate, StoryAgreement, StoryAnswer, StoryDecision};
