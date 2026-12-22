//! Site bounded context — domain layer.
//!
//! The editorial content around the owner's work: the quotes, the steps of
//! the home page's journey that each carry one, the reading notebook (books
//! and the passage kept from each) and the publications put forward on the
//! home page. Pure rules, no I/O.

mod book;
mod error;
mod journey;
mod post;
mod quote;
mod repository;

pub use book::{Book, BookText};
pub use error::ValidationError;
pub use journey::JourneyStep;
pub use post::{Network, NotablePost, PostText};
pub use quote::{OriginalLanguage, Quote, QuoteSlug, QuoteTranslation};
pub use repository::{NotablePostRepository, QuoteRepository, ReadingRepository};
