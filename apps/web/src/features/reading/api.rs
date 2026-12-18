#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

use leptos::prelude::*;

use super::BookView;

#[cfg(feature = "ssr")]
fn language(code: &str) -> Result<sk_kernel::Language, ServerFnError> {
    code.parse()
        .map_err(|error: sk_kernel::UnknownLanguage| ServerFnError::new(error.to_string()))
}

#[cfg(feature = "ssr")]
#[expect(clippy::needless_pass_by_value, reason = "used with `map_err`")]
fn failed(error: site_application::SiteError) -> ServerFnError {
    tracing::error!(?error, "cannot read the reading notebook");
    ServerFnError::new("cannot read the reading notebook")
}

/// The notebook in a language of the site (`fr`, `en`), in its order.
#[server]
pub(crate) async fn fetch_reading_notebook(
    language: String,
) -> Result<Vec<BookView>, ServerFnError> {
    use site_application::queries::GetReadingNotebook;
    use sk_kernel::QueryHandler;

    use crate::server::session::app_state;

    let books = app_state()?
        .get_reading_notebook
        .handle(GetReadingNotebook {
            language: self::language(&language)?,
        })
        .await
        .map_err(failed)?;
    Ok(books.into_iter().map(BookView::from).collect())
}

/// A book of the notebook drawn at random, whose passage closes the page;
/// `None` while the notebook is empty.
#[server]
pub(crate) async fn fetch_footer_quote(
    language: String,
) -> Result<Option<BookView>, ServerFnError> {
    use std::hash::{BuildHasher, RandomState};

    use site_application::queries::GetFooterQuote;
    use sk_kernel::QueryHandler;

    use crate::server::session::app_state;

    // Each `RandomState` hashes with new random keys: a good enough draw.
    let draw = RandomState::new().hash_one(0_u8);
    let book = app_state()?
        .get_footer_quote
        .handle(GetFooterQuote {
            language: self::language(&language)?,
            draw,
        })
        .await
        .map_err(failed)?;
    Ok(book.map(BookView::from))
}
