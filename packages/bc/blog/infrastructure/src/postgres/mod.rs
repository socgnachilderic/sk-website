//! PostgreSQL adapters, built on `sqlx`.

mod blog_repository;
mod rows;

pub use blog_repository::PgBlogRepository;
