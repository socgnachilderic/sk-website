//! Test doubles shared by the use case tests.

#![allow(
    clippy::unused_async_trait_impl,
    reason = "the repository port is asynchronous; the in-memory double has nothing to await"
)]

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use site_domain::{JourneyStep, Quote, QuoteRepository, QuoteSlug, QuoteTranslation};
use sk_kernel::{Language, RepositoryError};

/// Keeps quotes and the journey in memory; enough to exercise the use cases
/// without a database.
#[derive(Debug, Default)]
pub(crate) struct InMemoryQuoteRepository {
    quotes: Mutex<BTreeMap<QuoteSlug, Quote>>,
    journey: Mutex<BTreeMap<JourneyStep, QuoteSlug>>,
}

impl InMemoryQuoteRepository {
    pub(crate) fn quote_count(&self) -> usize {
        lock(&self.quotes).len()
    }

    pub(crate) fn journey_slugs(&self) -> Vec<(JourneyStep, String)> {
        lock(&self.journey)
            .iter()
            .map(|(step, slug)| (*step, slug.to_string()))
            .collect()
    }
}

/// A poisoned lock only means another test thread panicked.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl QuoteRepository for InMemoryQuoteRepository {
    async fn save(&self, quote: &Quote) -> Result<(), RepositoryError> {
        lock(&self.quotes).insert(quote.slug().clone(), quote.clone());
        Ok(())
    }

    async fn find(&self, slug: &QuoteSlug) -> Result<Option<Quote>, RepositoryError> {
        Ok(lock(&self.quotes).get(slug).cloned())
    }

    async fn set_journey(&self, steps: &[(JourneyStep, QuoteSlug)]) -> Result<(), RepositoryError> {
        *lock(&self.journey) = steps.iter().cloned().collect();
        Ok(())
    }

    async fn journey(&self) -> Result<Vec<(JourneyStep, Quote)>, RepositoryError> {
        let quotes = lock(&self.quotes);
        Ok(lock(&self.journey)
            .iter()
            .filter_map(|(step, slug)| quotes.get(slug).map(|quote| (*step, quote.clone())))
            .collect())
    }
}

/// An English quote with a French translation.
pub(crate) fn quote(slug: &str) -> Quote {
    let text = |note: Option<&str>| {
        QuoteTranslation::new("Know thyself.", "Delphi", None, None, note)
            .expect("valid translation")
    };
    Quote::new(
        slug.parse().expect("valid slug"),
        "en".parse().expect("valid code"),
        [
            (Language::English, text(None)),
            (Language::French, text(Some("traduit de l'anglais"))),
        ],
    )
    .expect("valid quote")
}

pub(crate) fn slug(value: &str) -> QuoteSlug {
    value.parse().expect("valid slug")
}
