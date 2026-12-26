use std::future::Future;

use sk_kernel::{Language, RepositoryError};

use crate::{
    Book, CopyLine, CopySpot, JourneyStep, NotablePost, PageName, Quote, QuoteSlug, SitePage,
};

/// Persistence port for [`Quote`]s and the journey steps they illustrate.
pub trait QuoteRepository: Send + Sync {
    /// Inserts the quote, or replaces the one with the same slug.
    fn save(&self, quote: &Quote) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn find(
        &self,
        slug: &QuoteSlug,
    ) -> impl Future<Output = Result<Option<Quote>, RepositoryError>> + Send;

    /// The whole library, by slug.
    fn all(&self) -> impl Future<Output = Result<Vec<Quote>, RepositoryError>> + Send;

    /// Removes a quote, and the journey steps' links to it. No book may keep
    /// it.
    fn delete(&self, slug: &QuoteSlug) -> impl Future<Output = Result<(), RepositoryError>> + Send;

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

/// Persistence port for what the owner writes of the site's own pages.
pub trait PageRepository: Send + Sync {
    /// Every line the owner rewrote.
    fn copy(&self) -> impl Future<Output = Result<Vec<CopyLine>, RepositoryError>> + Send;

    /// Keeps `lines` and gives the spots of `reset` back to the code, all or
    /// nothing.
    fn save_copy(
        &self,
        lines: &[CopyLine],
        reset: &[(CopySpot, Language)],
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// A page, blank until something is written of it.
    fn page(
        &self,
        name: PageName,
    ) -> impl Future<Output = Result<SitePage, RepositoryError>> + Send;

    fn save_page(
        &self,
        page: &SitePage,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;
}
