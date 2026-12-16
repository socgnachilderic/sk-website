//! Site bounded context — application layer.
//!
//! Use cases orchestrating the domain through the [`QuoteRepository`] port.
//! They return plain DTOs, so the presentation layer never handles domain
//! objects.
//!
//! [`QuoteRepository`]: site_domain::QuoteRepository

pub mod commands;
mod dto;
mod error;
pub mod queries;
#[cfg(test)]
mod testing;

pub use dto::JourneyQuoteDto;
pub use error::SiteError;
