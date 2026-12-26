//! Site bounded context — domain layer.
//!
//! The editorial content around the owner's work: the quotes, the steps of
//! the home page's journey that each carry one, the reading notebook (books
//! and the passage kept from each), the publications put forward on the home
//! page, the lines the owner rewrites and the pages they tell. Pure rules,
//! no I/O.

mod book;
mod copy;
mod error;
mod journey;
mod page;
mod post;
mod quote;
mod repository;

pub use book::{Book, BookText};
pub use copy::{CopyLine, CopySpot};
pub use error::ValidationError;
pub use journey::JourneyStep;
pub use page::{PageName, PageText, SitePage};
pub use post::{Network, NotablePost, PostText};
pub use quote::{OriginalLanguage, Quote, QuoteSlug, QuoteTranslation};
pub use repository::{NotablePostRepository, PageRepository, QuoteRepository, ReadingRepository};
