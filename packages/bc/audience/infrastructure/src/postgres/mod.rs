//! PostgreSQL adapters, built on `sqlx`.

mod traffic_repository;

pub use traffic_repository::PgTrafficRepository;
