use std::sync::Arc;

use site_domain::ReadingRepository;
use sk_kernel::{Language, QueryHandler};

use crate::{BookDto, SiteError};

/// Reads the reading notebook in one language, in its order. A book whose
/// passage has no text in that language is left out.
#[derive(Debug, Clone, Copy)]
pub struct GetReadingNotebook {
    pub language: Language,
}

#[derive(Debug)]
pub struct GetReadingNotebookHandler<R> {
    reading: Arc<R>,
}

impl<R> GetReadingNotebookHandler<R> {
    pub fn new(reading: Arc<R>) -> Self {
        Self { reading }
    }
}

impl<R: ReadingRepository> QueryHandler<GetReadingNotebook> for GetReadingNotebookHandler<R> {
    type Output = Vec<BookDto>;
    type Error = SiteError;

    async fn handle(&self, query: GetReadingNotebook) -> Result<Vec<BookDto>, SiteError> {
        Ok(self
            .reading
            .books()
            .await?
            .iter()
            .filter_map(|(book, quote)| {
                quote
                    .translation(query.language)
                    .map(|passage| BookDto::new(book, query.language, passage))
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use site_domain::Quote;

    use super::*;
    use crate::testing::{InMemoryReading, book, quote};

    #[tokio::test]
    async fn a_book_reads_with_its_passage() {
        let reading = Arc::new(InMemoryReading::default());
        reading.store(vec![(book("first", "delphi"), quote("delphi"))]);

        let books = GetReadingNotebookHandler::new(reading)
            .handle(GetReadingNotebook {
                language: Language::French,
            })
            .await
            .expect("read");

        assert_eq!(books.len(), 1);
        assert_eq!(books[0].passage.text, "Know thyself.");
        assert_eq!(
            books[0].passage.translation_note.as_deref(),
            Some("traduit de l'anglais")
        );
    }

    #[tokio::test]
    async fn a_passage_without_the_language_leaves_its_book_out() {
        let only_english = Quote::new(
            "only".parse().expect("a slug"),
            "en".parse().expect("a code"),
            quote("only")
                .translations()
                .filter(|(language, _)| *language == Language::English)
                .map(|(language, text)| (language, text.clone()))
                .collect::<Vec<_>>(),
        )
        .expect("a quote");
        let reading = Arc::new(InMemoryReading::default());
        reading.store(vec![(book("first", "only"), only_english)]);

        let books = GetReadingNotebookHandler::new(reading)
            .handle(GetReadingNotebook {
                language: Language::French,
            })
            .await
            .expect("read");

        assert_eq!(books, []);
    }
}
