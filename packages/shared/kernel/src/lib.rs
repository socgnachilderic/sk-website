//! Shared kernel.
//!
//! Holds the few conventions every bounded context agrees on, and nothing
//! business-specific: the CQRS handler contracts, the error a repository
//! reports when its storage fails, the languages content is written in, who
//! asks for a use case with the grants they hold, and the value objects that
//! name and date things across contexts (slugs, months, periods).

mod access;
mod calendar;
mod cqrs;
mod language;
mod repository;
mod slug;
mod value;
mod visibility;

pub use access::{AccessDenied, Actor, Grant, UnknownGrant};
pub use calendar::{Period, YearMonth};
pub use cqrs::{CommandHandler, QueryHandler};
pub use language::{Language, UnknownLanguage};
pub use repository::RepositoryError;
pub use slug::Slug;
pub use value::InvalidValue;
pub use visibility::{UnknownVisibility, Visibility};
