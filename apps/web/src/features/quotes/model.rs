use serde::{Deserialize, Serialize};

/// A quote as one journey step shows it, in the page's language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct QuoteView {
    /// The journey step: `interface`, `api`, `domain`, `data`, `return`,
    /// `long-loop` or `response`.
    pub(crate) step: String,
    pub(crate) text: String,
    pub(crate) author: String,
    pub(crate) work: Option<String>,
    /// A year or a passage.
    pub(crate) date: Option<String>,
    /// Who translated the text, or from which language; absent for an
    /// original.
    pub(crate) translation_note: Option<String>,
}

#[cfg(feature = "ssr")]
impl From<site_application::JourneyQuoteDto> for QuoteView {
    fn from(quote: site_application::JourneyQuoteDto) -> Self {
        Self {
            step: quote.step,
            text: quote.text,
            author: quote.author,
            work: quote.work,
            date: quote.date,
            translation_note: quote.translation_note,
        }
    }
}
