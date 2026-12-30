//! PostgreSQL adapters, built on `sqlx`.

mod availability_repository;
mod catalogue_repository;
mod catalogue_rows;
mod presentation_repository;
mod reading_records;
mod snapshot_repository;

pub use availability_repository::PgAvailabilityRepository;
pub use catalogue_repository::PgCatalogueRepository;
pub use presentation_repository::PgPresentationRepository;
pub use reading_records::PgReadingRecords;
pub use snapshot_repository::PgSnapshotRepository;
