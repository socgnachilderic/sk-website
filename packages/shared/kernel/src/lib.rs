//! Shared kernel.
//!
//! Holds the few conventions every bounded context agrees on, and nothing
//! business-specific: the CQRS handler contracts and the error a repository
//! reports when its storage fails.

mod cqrs;
mod repository;

pub use cqrs::{CommandHandler, QueryHandler};
pub use repository::RepositoryError;
