//! Use cases that only read.

mod get_footer_quote;
mod get_journey_quotes;
mod get_notable_posts;
mod get_reading_notebook;

pub use get_footer_quote::{GetFooterQuote, GetFooterQuoteHandler};
pub use get_journey_quotes::{GetJourneyQuotes, GetJourneyQuotesHandler};
pub use get_notable_posts::{GetNotablePosts, GetNotablePostsHandler};
pub use get_reading_notebook::{GetReadingNotebook, GetReadingNotebookHandler};
