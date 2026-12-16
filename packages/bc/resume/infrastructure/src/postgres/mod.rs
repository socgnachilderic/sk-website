//! PostgreSQL adapters, built on `sqlx`.

mod availability_repository;

pub use availability_repository::PgAvailabilityRepository;
