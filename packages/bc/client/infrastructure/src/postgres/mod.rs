//! `PostgreSQL` persistence.

mod activity_repository;
mod board_repository;
mod document_repository;
mod feedback_repository;
mod following_repository;
mod message_repository;
mod organisation_repository;
mod person_records;
mod project_repository;
mod request_repository;

pub use activity_repository::PgActivityRepository;
pub use board_repository::PgBoardRepository;
pub use document_repository::PgDocumentRepository;
pub use feedback_repository::PgFeedbackRepository;
pub use following_repository::PgFollowingRepository;
pub use message_repository::PgMessageRepository;
pub use organisation_repository::PgOrganisationRepository;
pub use person_records::PgClientRecords;
pub use project_repository::PgProjectRepository;
pub use request_repository::PgContactRequestRepository;

use client_domain::{Author, ValidationError};
use sk_kernel::RepositoryError;
use uuid::Uuid;

fn corrupted(error: &ValidationError) -> RepositoryError {
    RepositoryError::CorruptedRecord(error.to_string())
}

/// Whose name a row carries: the owner's when it has none.
fn signed(client: Option<Uuid>, name: Option<String>) -> Author {
    match (client, name) {
        (Some(account), Some(name)) => Author::Client { account, name },
        _ => Author::Owner,
    }
}

/// How an author is written in a row; [`signed`] reads it back.
fn signature(author: &Author) -> (Option<Uuid>, Option<&str>) {
    match author {
        Author::Owner => (None, None),
        Author::Client { account, name } => (Some(*account), Some(name.as_str())),
    }
}
