use serde::{Deserialize, Serialize};
use site_domain::{JourneyStep, QuoteTranslation};

/// The quote of a journey step, in the language asked for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JourneyQuoteDto {
    /// The step's slug: `interface`, `api`, `domain`, `data`, `return`,
    /// `long-loop` or `response`.
    pub step: String,
    pub text: String,
    pub author: String,
    pub work: Option<String>,
    /// A year or a passage.
    pub date: Option<String>,
    /// Present when the text is a translation: who translated it, or from
    /// which language.
    pub translation_note: Option<String>,
}

impl JourneyQuoteDto {
    pub(crate) fn new(step: JourneyStep, translation: &QuoteTranslation) -> Self {
        Self {
            step: step.slug().to_owned(),
            text: translation.text().to_owned(),
            author: translation.author().to_owned(),
            work: translation.work().map(str::to_owned),
            date: translation.date().map(str::to_owned),
            translation_note: translation.translation_note().map(str::to_owned),
        }
    }
}
