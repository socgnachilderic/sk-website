//! Discussion bounded context — domain layer.
//!
//! What readers write under what the site publishes: a comment, and the
//! answers to it, one level deep. A newcomer's first comment waits for the
//! owner, who may hide or remove any, and block whoever wrote it.

mod comment;
mod commenter;
mod error;
mod report;
mod repository;
mod target;
mod text;

pub use comment::{Author, Comment, CommentId, CommentRecord, Deed, State};
pub use commenter::Commenter;
pub use error::ValidationError;
pub use report::{Reason, Report};
pub use repository::DiscussionRepository;
pub use target::{Target, TargetKind, UnknownTarget};
pub use text::CommentText;
