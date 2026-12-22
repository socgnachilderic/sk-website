//! Site bounded context — application layer.
//!
//! Use cases orchestrating the domain through the [`QuoteRepository`],
//! [`ReadingRepository`] and [`NotablePostRepository`] ports.
//! They return plain DTOs, so the presentation layer never handles domain
//! objects.
//!
//! [`QuoteRepository`]: site_domain::QuoteRepository
//! [`ReadingRepository`]: site_domain::ReadingRepository
//! [`NotablePostRepository`]: site_domain::NotablePostRepository

pub mod commands;
mod dto;
mod error;
pub mod queries;
#[cfg(test)]
mod testing;

pub use dto::{BookDto, JourneyQuoteDto, PassageDto, PostDto};
pub use error::SiteError;
