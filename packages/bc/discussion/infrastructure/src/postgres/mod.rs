//! `PostgreSQL` persistence.

mod discussion_repository;
mod person_records;

pub use discussion_repository::PgDiscussionRepository;
pub use person_records::PgDiscussionRecords;
