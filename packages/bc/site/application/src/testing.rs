//! Test doubles shared by the use case tests.

#![allow(
    clippy::unused_async_trait_impl,
    reason = "the repository port is asynchronous; the in-memory double has nothing to await"
)]

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use site_domain::{
    Book, BookText, JourneyStep, Network, NotablePost, NotablePostRepository, PostText, Quote,
    QuoteRepository, QuoteSlug, QuoteTranslation, ReadingRepository,
};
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

/// Keeps the reading notebook in memory, each book with its quote.
#[derive(Debug, Default)]
pub(crate) struct InMemoryReading {
    books: Mutex<Vec<(Book, Quote)>>,
}

impl InMemoryReading {
    pub(crate) fn store(&self, books: Vec<(Book, Quote)>) {
        *lock(&self.books) = books;
    }

    pub(crate) fn slugs(&self) -> Vec<String> {
        lock(&self.books)
            .iter()
            .map(|(book, _)| book.slug().to_string())
            .collect()
    }
}

impl ReadingRepository for InMemoryReading {
    async fn replace_books(&self, books: &[Book]) -> Result<(), RepositoryError> {
        let stored = books
            .iter()
            .map(|book| (book.clone(), quote(book.passage().as_str())))
            .collect();
        self.store(stored);
        Ok(())
    }

    async fn books(&self) -> Result<Vec<(Book, Quote)>, RepositoryError> {
        Ok(lock(&self.books).clone())
    }
}

/// Keeps the publications in memory.
#[derive(Debug, Default)]
pub(crate) struct InMemoryPosts {
    posts: Mutex<Vec<NotablePost>>,
}

impl NotablePostRepository for InMemoryPosts {
    async fn replace_posts(&self, posts: &[NotablePost]) -> Result<(), RepositoryError> {
        *lock(&self.posts) = posts.to_vec();
        Ok(())
    }

    async fn posts(&self) -> Result<Vec<NotablePost>, RepositoryError> {
        Ok(lock(&self.posts).clone())
    }
}

fn in_every_language<T: Clone>(value: &T) -> BTreeMap<Language, T> {
    Language::ALL
        .into_iter()
        .map(|language| (language, value.clone()))
        .collect()
}

/// A book that keeps the quote `passage`.
pub(crate) fn book(slug: &str, passage: &str) -> Book {
    let text = BookText::new("Know Thyself", "Delphi", None).expect("a text");
    Book::new(
        slug.parse().expect("a slug"),
        passage.parse().expect("a slug"),
        Some(2020),
        in_every_language(&text),
    )
    .expect("a book")
}

/// A post on `LinkedIn`, of November 2026.
pub(crate) fn post(slug: &str) -> NotablePost {
    let text = PostText::new("On boundaries", "Why contexts stay apart.").expect("a text");
    NotablePost::new(
        slug.parse().expect("a slug"),
        Network::LinkedIn,
        "https://www.linkedin.com/posts/example",
        "2026-11".parse().expect("a month"),
        in_every_language(&text),
    )
    .expect("a post")
}
