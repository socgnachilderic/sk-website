//! Shared kernel.
//!
//! Holds the few conventions every bounded context agrees on, and nothing
//! business-specific: the CQRS handler contracts, the error a repository
//! reports when its storage fails, the languages content is written in, and
//! who asks for a use case with the grants they hold.

mod access;
mod cqrs;
mod language;
mod repository;

pub use access::{AccessDenied, Actor, Grant, UnknownGrant};
pub use cqrs::{CommandHandler, QueryHandler};
pub use language::{Language, UnknownLanguage};
pub use repository::RepositoryError;
