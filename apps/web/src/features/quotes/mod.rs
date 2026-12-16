//! Quotes kept by the owner, read from the site bounded context: the
//! epigraph of each step of the home page's journey.

mod api;
mod epigraph;
mod model;

pub(crate) use api::fetch_journey_quotes;
pub(crate) use epigraph::Epigraph;
pub(crate) use model::QuoteView;
