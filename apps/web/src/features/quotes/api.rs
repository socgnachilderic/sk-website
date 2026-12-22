#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

use leptos::prelude::*;

use super::QuoteView;
use crate::i18n::Locale;
use crate::shared::error::AppError;

/// Reads the quotes of the home page's journey in a language of the site,
/// in journey order.
#[server]
pub(crate) async fn fetch_journey_quotes(language: Locale) -> Result<Vec<QuoteView>, AppError> {
    use site_application::queries::GetJourneyQuotes;
    use sk_kernel::QueryHandler;

    let language = sk_kernel::Language::from(language);
    let state = crate::server::session::app_state()?;

    let quotes = state
        .get_journey_quotes
        .handle(GetJourneyQuotes { language })
        .await
        .map_err(|error| AppError::failed(&error, "read the journey quotes"))?;

    Ok(quotes.into_iter().map(QuoteView::from).collect())
}
