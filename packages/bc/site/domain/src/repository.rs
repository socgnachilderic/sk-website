use std::future::Future;

use sk_kernel::RepositoryError;

use crate::{JourneyStep, Quote, QuoteSlug};

/// Persistence port for [`Quote`]s and the journey steps they illustrate.
pub trait QuoteRepository: Send + Sync {
    /// Inserts the quote, or replaces the one with the same slug.
    fn save(&self, quote: &Quote) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn find(
        &self,
        slug: &QuoteSlug,
    ) -> impl Future<Output = Result<Option<Quote>, RepositoryError>> + Send;

    /// Replaces the whole journey: each step listed gets its quote, the
    /// others get none. Every slug must name a saved quote.
    fn set_journey(
        &self,
        steps: &[(JourneyStep, QuoteSlug)],
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// The steps that carry a quote, in journey order.
    fn journey(
        &self,
    ) -> impl Future<Output = Result<Vec<(JourneyStep, Quote)>, RepositoryError>> + Send;
}
