//! PostgreSQL adapters, built on `sqlx`.

mod quote_repository;
mod quote_rows;

pub use quote_repository::PgQuoteRepository;
