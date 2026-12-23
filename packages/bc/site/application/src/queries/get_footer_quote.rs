use std::sync::Arc;

use site_domain::ReadingRepository;
use sk_kernel::{Language, QueryHandler};

use super::{GetReadingNotebook, GetReadingNotebookHandler};
use crate::{BookDto, SiteError};

/// Picks the book whose passage closes a page. The caller draws the number,
/// so the choice changes from one visit to the next while the use case stays
/// predictable.
#[derive(Debug, Clone, Copy)]
pub struct GetFooterQuote {
    pub language: Language,
    pub draw: u64,
}

#[derive(Debug)]
pub struct GetFooterQuoteHandler<R> {
    notebook: GetReadingNotebookHandler<R>,
}

impl<R> GetFooterQuoteHandler<R> {
    pub fn new(reading: Arc<R>) -> Self {
        Self {
            notebook: GetReadingNotebookHandler::new(reading),
        }
    }
}

impl<R: ReadingRepository> QueryHandler<GetFooterQuote> for GetFooterQuoteHandler<R> {
    /// `None` while the notebook is empty.
    type Output = Option<BookDto>;
    type Error = SiteError;

    async fn handle(&self, query: GetFooterQuote) -> Result<Option<BookDto>, SiteError> {
        let mut books = self
            .notebook
            .handle(GetReadingNotebook {
                language: query.language,
            })
            .await?;

        if books.is_empty() {
            return Ok(None);
        }

        let count = u64::try_from(books.len()).unwrap_or(u64::MAX);
        let index = usize::try_from(query.draw % count).unwrap_or_default();
        Ok(Some(books.swap_remove(index)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{InMemoryReading, book, quote};

    #[tokio::test]
    async fn the_draw_picks_among_the_books() {
        let reading = Arc::new(InMemoryReading::default());
        reading.store(vec![
            (book("first", "delphi"), quote("delphi")),
            (book("second", "delphi"), quote("delphi")),
        ]);
        let footer = GetFooterQuoteHandler::new(reading);
        let pick = |draw| {
            let footer = &footer;
            async move {
                footer
                    .handle(GetFooterQuote {
                        language: Language::English,
                        draw,
                    })
                    .await
                    .expect("read")
                    .map(|book| book.slug)
            }
        };

        assert_eq!(pick(0).await.as_deref(), Some("first"));
        assert_eq!(pick(3).await.as_deref(), Some("second"));
    }

    #[tokio::test]
    async fn an_empty_notebook_has_no_quote() {
        let quote = GetFooterQuoteHandler::new(Arc::new(InMemoryReading::default()))
            .handle(GetFooterQuote {
                language: Language::English,
                draw: 7,
            })
            .await
            .expect("read");

        assert_eq!(quote, None);
    }
}
