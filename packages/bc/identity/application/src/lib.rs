//! Identity bounded context — application layer.
//!
//! Use cases orchestrating the domain through the [`UserRepository`] port.
//! Commands change state, queries only read it; both return plain DTOs so the
//! presentation layer never handles domain objects.
//!
//! [`UserRepository`]: identity_domain::UserRepository

pub mod commands;
mod dto;
mod error;
pub mod queries;
#[cfg(test)]
mod testing;

pub use dto::UserDto;
pub use error::IdentityError;
