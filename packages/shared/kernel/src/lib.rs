//! Shared kernel.
//!
//! Holds the few conventions every bounded context agrees on, and nothing
//! business-specific: the CQRS handler contracts, the error a repository
//! reports when its storage fails, and the languages content is written in.

mod cqrs;
mod language;
mod repository;

pub use cqrs::{CommandHandler, QueryHandler};
pub use language::{Language, UnknownLanguage};
pub use repository::RepositoryError;
