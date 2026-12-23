use std::collections::BTreeSet;
use std::sync::Arc;

use site_domain::{JourneyStep, Quote, QuoteRepository, QuoteSlug};
use sk_kernel::CommandHandler;

use crate::SiteError;

/// Imports quotes from a content file: each one replaces the quote with the
/// same slug. When `journey` is given, it replaces the quotes of the home
/// page's steps; it may name quotes imported earlier.
#[derive(Debug, Clone)]
pub struct ImportQuotes {
    pub quotes: Vec<Quote>,
    pub journey: Option<Vec<(JourneyStep, QuoteSlug)>>,
}

/// What an import changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImportReport {
    pub quotes: usize,
    /// Steps given a quote, or `None` when the journey was left as it was.
    pub journey_steps: Option<usize>,
}

#[derive(Debug)]
pub struct ImportQuotesHandler<R> {
    quotes: Arc<R>,
}

impl<R> ImportQuotesHandler<R> {
    pub fn new(quotes: Arc<R>) -> Self {
        Self { quotes }
    }
}

impl<R: QuoteRepository> ImportQuotesHandler<R> {
    /// Rejects the journey before anything is written, so a bad file changes
    /// nothing.
    async fn check_journey(
        &self,
        journey: &[(JourneyStep, QuoteSlug)],
        imported: &BTreeSet<&QuoteSlug>,
    ) -> Result<(), SiteError> {
        let mut steps = BTreeSet::new();

        for (step, slug) in journey {
            if !steps.insert(*step) {
                return Err(SiteError::DuplicateJourneyStep(*step));
            }

            if !imported.contains(slug) && self.quotes.find(slug).await?.is_none() {
                return Err(SiteError::UnknownQuote(slug.clone()));
            }
        }

        Ok(())
    }
}

impl<R: QuoteRepository> CommandHandler<ImportQuotes> for ImportQuotesHandler<R> {
    type Output = ImportReport;
    type Error = SiteError;

    async fn handle(&self, command: ImportQuotes) -> Result<ImportReport, SiteError> {
        let mut imported = BTreeSet::new();

        for quote in &command.quotes {
            if !imported.insert(quote.slug()) {
                return Err(SiteError::DuplicateQuote(quote.slug().clone()));
            }
        }

        if let Some(journey) = &command.journey {
            self.check_journey(journey, &imported).await?;
        }

        for quote in &command.quotes {
            self.quotes.save(quote).await?;
        }

        if let Some(journey) = &command.journey {
            self.quotes.set_journey(journey).await?;
        }

        Ok(ImportReport {
            quotes: command.quotes.len(),
            journey_steps: command.journey.as_ref().map(Vec::len),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{InMemoryQuoteRepository, quote, slug};

    #[tokio::test]
    async fn imports_quotes_and_the_journey() {
        let repository = Arc::new(InMemoryQuoteRepository::default());
        let report = ImportQuotesHandler::new(repository.clone())
            .handle(ImportQuotes {
                quotes: vec![quote("delphi"), quote("gall")],
                journey: Some(vec![(JourneyStep::Api, slug("gall"))]),
            })
            .await
            .expect("import succeeds");

        assert_eq!(
            report,
            ImportReport {
                quotes: 2,
                journey_steps: Some(1)
            }
        );
        assert_eq!(repository.quote_count(), 2);
        assert_eq!(
            repository.journey_slugs(),
            vec![(JourneyStep::Api, "gall".to_owned())]
        );
    }

    #[tokio::test]
    async fn the_journey_may_name_a_quote_imported_before() {
        let repository = Arc::new(InMemoryQuoteRepository::default());
        let handler = ImportQuotesHandler::new(repository.clone());
        handler
            .handle(ImportQuotes {
                quotes: vec![quote("delphi")],
                journey: None,
            })
            .await
            .expect("first import succeeds");

        let report = handler
            .handle(ImportQuotes {
                quotes: vec![],
                journey: Some(vec![(JourneyStep::Response, slug("delphi"))]),
            })
            .await
            .expect("second import succeeds");

        assert_eq!(report.journey_steps, Some(1));
    }

    #[tokio::test]
    async fn a_bad_journey_changes_nothing() {
        let repository = Arc::new(InMemoryQuoteRepository::default());
        let handler = ImportQuotesHandler::new(repository.clone());

        let unknown = handler
            .handle(ImportQuotes {
                quotes: vec![quote("delphi")],
                journey: Some(vec![(JourneyStep::Api, slug("nowhere"))]),
            })
            .await;
        let twice = handler
            .handle(ImportQuotes {
                quotes: vec![quote("delphi")],
                journey: Some(vec![
                    (JourneyStep::Api, slug("delphi")),
                    (JourneyStep::Api, slug("delphi")),
                ]),
            })
            .await;

        assert!(matches!(unknown, Err(SiteError::UnknownQuote(s)) if s.as_str() == "nowhere"));
        assert!(matches!(
            twice,
            Err(SiteError::DuplicateJourneyStep(JourneyStep::Api))
        ));
        assert_eq!(repository.quote_count(), 0);
    }

    #[tokio::test]
    async fn rejects_a_quote_listed_twice() {
        let result = ImportQuotesHandler::new(Arc::new(InMemoryQuoteRepository::default()))
            .handle(ImportQuotes {
                quotes: vec![quote("delphi"), quote("delphi")],
                journey: None,
            })
            .await;

        assert!(matches!(result, Err(SiteError::DuplicateQuote(s)) if s.as_str() == "delphi"));
    }
}
