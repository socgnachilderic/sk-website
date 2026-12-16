#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

use leptos::prelude::*;

use super::QuoteView;

/// Reads the quotes of the home page's journey in a language of the site
/// (`fr`, `en`), in journey order.
#[server]
pub(crate) async fn fetch_journey_quotes(
    language: String,
) -> Result<Vec<QuoteView>, ServerFnError> {
    use site_application::queries::GetJourneyQuotes;
    use sk_kernel::{Language, QueryHandler};

    use crate::server::AppState;

    let language = language
        .parse::<Language>()
        .map_err(|error| ServerFnError::new(error.to_string()))?;
    let state = use_context::<AppState>()
        .ok_or_else(|| ServerFnError::new("application state is not configured"))?;

    let quotes = state
        .get_journey_quotes
        .handle(GetJourneyQuotes { language })
        .await
        .map_err(|error| {
            tracing::error!(?error, "cannot read the journey quotes");
            ServerFnError::new("cannot read the journey quotes")
        })?;

    Ok(quotes.into_iter().map(QuoteView::from).collect())
}
