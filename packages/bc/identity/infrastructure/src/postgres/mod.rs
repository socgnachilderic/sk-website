//! PostgreSQL adapters, built on `sqlx`.

mod user_repository;
mod user_row;

pub use user_repository::PgUserRepository;
