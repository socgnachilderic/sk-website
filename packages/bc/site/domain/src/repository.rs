use std::future::Future;

use sk_kernel::RepositoryError;

use crate::{Book, JourneyStep, NotablePost, Quote, QuoteSlug};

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

/// Persistence port for the reading notebook.
pub trait ReadingRepository: Send + Sync {
    /// Replaces the whole notebook with `books`, in their order. Every
    /// passage must name a saved quote.
    fn replace_books(
        &self,
        books: &[Book],
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// The books in their order, each with the quote kept from it.
    fn books(&self) -> impl Future<Output = Result<Vec<(Book, Quote)>, RepositoryError>> + Send;
}

/// Persistence port for the publications put forward on the home page.
pub trait NotablePostRepository: Send + Sync {
    /// Replaces every publication with `posts`, in their order.
    fn replace_posts(
        &self,
        posts: &[NotablePost],
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// The publications in their order.
    fn posts(&self) -> impl Future<Output = Result<Vec<NotablePost>, RepositoryError>> + Send;
}
