//! Site bounded context — application layer.
//!
//! Use cases orchestrating the domain through the [`QuoteRepository`],
//! [`ReadingRepository`], [`NotablePostRepository`] and [`PageRepository`]
//! ports. Everyone reads; only the owner writes, and the grant is checked
//! here.
//! They return plain DTOs, so the presentation layer never handles domain
//! objects.
//!
//! [`QuoteRepository`]: site_domain::QuoteRepository
//! [`ReadingRepository`]: site_domain::ReadingRepository
//! [`NotablePostRepository`]: site_domain::NotablePostRepository
//! [`PageRepository`]: site_domain::PageRepository

pub mod commands;
mod dto;
mod error;
pub mod queries;
#[cfg(test)]
mod testing;

pub use dto::{
    BookDto, BookTextDto, CopyLineDto, JourneyQuoteDto, OwnerBookDto, OwnerPageDto, OwnerPostDto,
    OwnerQuoteDto, PageDto, PassageDto, PostDto, PostTextDto, QuoteTextDto,
};
pub use error::SiteError;
