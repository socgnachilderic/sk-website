use std::collections::BTreeSet;
use std::sync::Arc;

use site_domain::{Book, QuoteRepository, ReadingRepository};
use sk_kernel::CommandHandler;

use crate::SiteError;

/// Replaces the reading notebook. Every book is checked first, its passage
/// included: a wrong file changes nothing.
#[derive(Debug, Clone)]
pub struct ImportReading {
    /// In their order.
    pub books: Vec<Book>,
}

#[derive(Debug)]
pub struct ImportReadingHandler<Q, R> {
    quotes: Arc<Q>,
    reading: Arc<R>,
}

impl<Q, R> ImportReadingHandler<Q, R> {
    pub fn new(quotes: Arc<Q>, reading: Arc<R>) -> Self {
        Self { quotes, reading }
    }
}

impl<Q: QuoteRepository, R: ReadingRepository> CommandHandler<ImportReading>
    for ImportReadingHandler<Q, R>
{
    /// How many books the notebook now holds.
    type Output = usize;
    type Error = SiteError;

    async fn handle(&self, command: ImportReading) -> Result<usize, SiteError> {
        let mut slugs = BTreeSet::new();

        for book in &command.books {
            if !slugs.insert(book.slug()) {
                return Err(SiteError::DuplicateBook(book.slug().to_string()));
            }

            if self.quotes.find(book.passage()).await?.is_none() {
                return Err(SiteError::UnknownPassage {
                    book: book.slug().to_string(),
                    quote: book.passage().clone(),
                });
            }
        }

        self.reading.replace_books(&command.books).await?;
        Ok(command.books.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{InMemoryQuoteRepository, InMemoryReading, book, quote};

    async fn quotes() -> Arc<InMemoryQuoteRepository> {
        let quotes = Arc::new(InMemoryQuoteRepository::default());
        quotes.save(&quote("delphi")).await.expect("saved");
        quotes
    }

    #[tokio::test]
    async fn importing_replaces_the_notebook() {
        let reading = Arc::new(InMemoryReading::default());
        let import = ImportReadingHandler::new(quotes().await, reading.clone());

        import
            .handle(ImportReading {
                books: vec![book("first", "delphi"), book("second", "delphi")],
            })
            .await
            .expect("imported");
        let count = import
            .handle(ImportReading {
                books: vec![book("second", "delphi")],
            })
            .await
            .expect("imported again");

        assert_eq!(count, 1);
        assert_eq!(reading.slugs(), ["second"]);
    }

    #[tokio::test]
    async fn a_passage_must_be_a_known_quote() {
        let reading = Arc::new(InMemoryReading::default());
        let result = ImportReadingHandler::new(quotes().await, reading.clone())
            .handle(ImportReading {
                books: vec![book("first", "delphi"), book("second", "nowhere")],
            })
            .await;

        assert!(matches!(result, Err(SiteError::UnknownPassage { .. })));
        assert!(reading.slugs().is_empty(), "nothing is written");
    }

    #[tokio::test]
    async fn a_book_twice_is_refused() {
        let result =
            ImportReadingHandler::new(quotes().await, Arc::new(InMemoryReading::default()))
                .handle(ImportReading {
                    books: vec![book("first", "delphi"), book("first", "delphi")],
                })
                .await;

        assert!(matches!(result, Err(SiteError::DuplicateBook(_))));
    }
}
