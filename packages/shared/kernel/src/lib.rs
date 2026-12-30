//! Shared kernel.
//!
//! Holds the few conventions every bounded context agrees on, and nothing
//! business-specific: the CQRS handler contracts, the error a repository
//! reports when its storage fails, the languages content is written in, who
//! asks for a use case with the grants they hold, and the value objects that
//! name and date things across contexts (slugs, months, periods), where the
//! owner's work stands (archive, trash) and the journal of their changes.

mod access;
mod audit;
mod calendar;
mod content;
mod cqrs;
mod language;
mod page;
mod personal;
mod repository;
mod search;
mod shelf;
mod slug;
mod value;
mod visibility;

pub use access::{AccessDenied, Actor, Grant, UnknownGrant};
pub use audit::{
    AuditEntry, AuditNote, AuditTrail, Audited, GATHERING_MINUTES, JournalLine, JournalPage,
    JournalQuery, MemoryTrail, Recorded, Subject,
};
pub use calendar::{Period, YearMonth};
pub use content::{CONTENT_CHANNEL, ContentTopic, UnknownTopic};
pub use cqrs::{CommandHandler, QueryHandler};
pub use language::{Language, UnknownLanguage};
pub use page::{Page, PageRequest, Sort, SortOrder};
pub use personal::{Person, PersonalRecords, Records};
pub use repository::RepositoryError;
pub use search::{SearchDocument, SearchHit, SearchIndex, SearchQuery, search_key};
pub use shelf::{Place, Shelf, ShelfError};
pub use slug::Slug;
pub use value::InvalidValue;
pub use visibility::{UnknownVisibility, Visibility};
