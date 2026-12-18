//! The owner's reading notebook, read from the site bounded context: the
//! books and the passage kept from each, and the one that closes a page.

mod api;
mod model;

pub(crate) use api::{fetch_footer_quote, fetch_reading_notebook};
pub(crate) use model::BookView;
