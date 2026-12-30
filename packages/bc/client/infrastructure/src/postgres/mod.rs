//! `PostgreSQL` persistence.

mod board_repository;
mod following_repository;
mod message_repository;
mod organisation_repository;
mod project_repository;
mod request_repository;

pub use board_repository::PgBoardRepository;
pub use following_repository::PgFollowingRepository;
pub use message_repository::PgMessageRepository;
pub use organisation_repository::PgOrganisationRepository;
pub use project_repository::PgProjectRepository;
pub use request_repository::PgContactRequestRepository;

use client_domain::ValidationError;
use sk_kernel::RepositoryError;

fn corrupted(error: &ValidationError) -> RepositoryError {
    RepositoryError::CorruptedRecord(error.to_string())
}
