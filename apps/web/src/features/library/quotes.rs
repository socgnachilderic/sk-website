#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::shared::error::AppError;
use crate::shared::i18n::Bilingual;

/// The steps of the journey a quote may illustrate, in its order. The code
/// fixes them, like the circuit they are drawn on.
pub(crate) const JOURNEY_STEPS: [&str; 7] = [
    "interface",
    "api",
    "domain",
    "data",
    "return",
    "long-loop",
    "response",
];

/// A quote in one language; a blank field is none.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct QuoteText {
    pub(crate) text: String,
    pub(crate) author: String,
    pub(crate) work: String,
    pub(crate) date: String,
    /// Who translated it; blank for the original.
    pub(crate) translation_note: String,
}

/// A quote as the owner edits it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct QuoteEntry {
    /// `None` until it is saved.
    pub(crate) slug: Option<String>,
    /// An ISO 639 code.
    pub(crate) original_language: String,
    pub(crate) texts: Bilingual<QuoteText>,
    /// The steps it illustrates.
    pub(crate) steps: Vec<String>,
}

/// Every quote, with the steps it illustrates.
#[server]
pub(crate) async fn list_owner_quotes() -> Result<Vec<QuoteEntry>, AppError> {
    use site_application::queries::OwnerQuotes;
    use sk_kernel::QueryHandler;

    use crate::features::site_pages::failure;
    use crate::server::session::{actor, app_state};

    let quotes = app_state()?
        .library
        .handle(OwnerQuotes {
            actor: actor().await?,
        })
        .await
        .map_err(|error| failure(error, "list the quotes"))?;
    Ok(quotes
        .into_iter()
        .map(|quote| QuoteEntry {
            slug: Some(quote.slug),
            original_language: quote.original_language,
            texts: Bilingual::of(quote.texts.into_iter().map(|text| {
                (
                    text.language,
                    QuoteText {
                        text: text.text,
                        author: text.author,
                        work: text.work.unwrap_or_default(),
                        date: text.date.unwrap_or_default(),
                        translation_note: text.translation_note.unwrap_or_default(),
                    },
                )
            })),
            steps: quote.steps,
        })
        .collect())
}

/// Saves a quote: a new one without a slug.
#[server(input = leptos::server_fn::codec::Json)]
pub(crate) async fn save_quote(quote: QuoteEntry) -> Result<(), AppError> {
    use site_application::commands::SaveQuote;
    use site_domain::QuoteTranslation;
    use sk_kernel::{CommandHandler, ContentTopic};

    use super::parsed;
    use crate::features::site_pages::failure;
    use crate::server::session::{actor, app_state};

    let translations = quote.texts.each(|told| {
        QuoteTranslation::new(
            &told.text,
            &told.author,
            Some(&told.work),
            Some(&told.date),
            Some(&told.translation_note),
        )
        .map_err(|error| AppError::rule(&error))
    })?;
    let state = app_state()?;
    state
        .librarian
        .handle(SaveQuote {
            actor: actor().await?,
            slug: quote.slug.as_deref().map(parsed).transpose()?,
            original_language: parsed(&quote.original_language)?,
            translations,
        })
        .await
        .map_err(|error| failure(error, "save the quote"))?;
    state.cache.forget(ContentTopic::Site);
    Ok(())
}

/// Removes a quote; refused while a book keeps it.
#[server]
pub(crate) async fn remove_quote(slug: String) -> Result<(), AppError> {
    use site_application::commands::RemoveQuote;
    use sk_kernel::{CommandHandler, ContentTopic};

    use super::parsed;
    use crate::features::site_pages::failure;
    use crate::server::session::{actor, app_state};

    let state = app_state()?;
    state
        .librarian
        .handle(RemoveQuote {
            actor: actor().await?,
            slug: parsed(&slug)?,
        })
        .await
        .map_err(|error| failure(error, "remove the quote"))?;
    state.cache.forget(ContentTopic::Site);
    Ok(())
}

/// Gives a step of the journey its quote, or none.
#[server]
pub(crate) async fn illustrate_step(step: String, quote: Option<String>) -> Result<(), AppError> {
    use site_application::commands::IllustrateStep;
    use sk_kernel::{CommandHandler, ContentTopic};

    use super::parsed;
    use crate::features::site_pages::failure;
    use crate::server::session::{actor, app_state};

    let state = app_state()?;
    state
        .librarian
        .handle(IllustrateStep {
            actor: actor().await?,
            step: parsed(&step)?,
            quote: quote.as_deref().map(parsed).transpose()?,
        })
        .await
        .map_err(|error| failure(error, "illustrate the step"))?;
    state.cache.forget(ContentTopic::Site);
    Ok(())
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;

    #[test]
    fn the_steps_are_those_of_the_context() {
        let known = site_domain::JourneyStep::ALL.map(site_domain::JourneyStep::slug);
        assert_eq!(JOURNEY_STEPS, known);
    }
}
