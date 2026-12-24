use std::sync::Arc;

use site_domain::QuoteRepository;
use sk_kernel::{Language, QueryHandler};

use crate::{JourneyQuoteDto, SiteError};

/// Reads the quotes of the home page's journey in one language, in journey
/// order. A quote without a text in that language is left out.
#[derive(Debug, Clone, Copy)]
pub struct GetJourneyQuotes {
    pub language: Language,
}

#[derive(Debug)]
pub struct GetJourneyQuotesHandler<R> {
    quotes: Arc<R>,
}

impl<R> GetJourneyQuotesHandler<R> {
    pub fn new(quotes: Arc<R>) -> Self {
        Self { quotes }
    }
}

impl<R: QuoteRepository> QueryHandler<GetJourneyQuotes> for GetJourneyQuotesHandler<R> {
    type Output = Vec<JourneyQuoteDto>;
    type Error = SiteError;

    async fn handle(&self, query: GetJourneyQuotes) -> Result<Vec<JourneyQuoteDto>, SiteError> {
        let journey = self.quotes.journey().await?;
        Ok(journey
            .iter()
            .filter_map(|(step, quote)| {
                quote
                    .translation(query.language)
                    .map(|translation| JourneyQuoteDto::new(*step, translation))
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use site_domain::{JourneyStep, Quote, QuoteTranslation};

    use super::*;
    use crate::testing::{InMemoryQuoteRepository, quote, slug};

    #[tokio::test]
    async fn reads_the_journey_in_the_language_asked_for() {
        let repository = Arc::new(InMemoryQuoteRepository::default());
        let french_only = Quote::new(
            slug("boileau"),
            "fr".parse().expect("valid code"),
            [(
                Language::French,
                QuoteTranslation::new("Ce que l'on conçoit bien…", "Boileau", None, None, None)
                    .expect("valid translation"),
            )],
        )
        .expect("valid quote");

        for quote in [quote("delphi"), french_only] {
            repository.save(&quote).await.expect("saved");
        }

        repository
            .set_journey(&[
                (JourneyStep::Response, slug("delphi")),
                (JourneyStep::Interface, slug("boileau")),
            ])
            .await
            .expect("journey set");
        let handler = GetJourneyQuotesHandler::new(repository);

        let french = handler
            .handle(GetJourneyQuotes {
                language: Language::French,
            })
            .await
            .expect("query succeeds");
        let english = handler
            .handle(GetJourneyQuotes {
                language: Language::English,
            })
            .await
            .expect("query succeeds");

        let steps =
            |quotes: &[JourneyQuoteDto]| quotes.iter().map(|q| q.step.clone()).collect::<Vec<_>>();
        assert_eq!(steps(&french), ["interface", "response"]);
        assert_eq!(
            french[1].translation_note.as_deref(),
            Some("traduit de l'anglais")
        );
        assert_eq!(steps(&english), ["response"]);
        assert_eq!(english[0].translation_note, None);
    }
}
