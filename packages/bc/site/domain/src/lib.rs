//! Site bounded context — domain layer.
//!
//! The editorial content around the owner's work: for now the quotes, and the
//! steps of the home page's journey that each carry one. Pure rules, no I/O.

mod error;
mod journey;
mod quote;
mod repository;

pub use error::ValidationError;
pub use journey::JourneyStep;
pub use quote::{OriginalLanguage, Quote, QuoteSlug, QuoteTranslation};
pub use repository::QuoteRepository;
