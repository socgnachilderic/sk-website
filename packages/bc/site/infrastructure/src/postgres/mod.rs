//! PostgreSQL adapters, built on `sqlx`.

mod page_repository;
mod post_repository;
mod quote_repository;
mod quote_rows;
mod reading_repository;

pub use page_repository::PgPageRepository;
pub use post_repository::PgNotablePostRepository;
pub use quote_repository::PgQuoteRepository;
pub use reading_repository::PgReadingRepository;
