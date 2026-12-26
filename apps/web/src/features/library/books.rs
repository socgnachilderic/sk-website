#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use super::Way;
use crate::shared::error::AppError;
use crate::shared::i18n::Bilingual;

/// A book in one language.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct BookText {
    pub(crate) title: String,
    pub(crate) author: String,
    /// What the owner took from it; blank for nothing yet.
    pub(crate) note: String,
}

/// A book of the notebook as the owner edits it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct BookEntry {
    /// `None` until it is saved.
    pub(crate) slug: Option<String>,
    /// The quote kept from it, by its slug.
    pub(crate) passage: String,
    /// The year it was finished; blank while it is being read.
    pub(crate) finished: String,
    pub(crate) texts: Bilingual<BookText>,
}

/// Every book, in the notebook's order.
#[server]
pub(crate) async fn list_owner_books() -> Result<Vec<BookEntry>, AppError> {
    use site_application::queries::OwnerBooks;
    use sk_kernel::QueryHandler;

    use crate::features::site_pages::failure;
    use crate::server::session::{actor, app_state};

    let books = app_state()?
        .library
        .handle(OwnerBooks {
            actor: actor().await?,
        })
        .await
        .map_err(|error| failure(error, "list the books"))?;
    Ok(books
        .into_iter()
        .map(|book| BookEntry {
            slug: Some(book.slug),
            passage: book.passage,
            finished: book
                .finished
                .map_or_else(String::new, |year| year.to_string()),
            texts: Bilingual::of(book.texts.into_iter().map(|text| {
                (
                    text.language,
                    BookText {
                        title: text.title,
                        author: text.author,
                        note: text.note.unwrap_or_default(),
                    },
                )
            })),
        })
        .collect())
}

/// Saves a book: a new one, put last, without a slug.
#[server(input = leptos::server_fn::codec::Json)]
pub(crate) async fn save_book(book: BookEntry) -> Result<(), AppError> {
    use site_application::commands::SaveBook;
    use sk_kernel::{CommandHandler, ContentTopic};

    use super::parsed;
    use crate::features::site_pages::failure;
    use crate::server::session::{actor, app_state};

    let texts = book.texts.each(|told| {
        site_domain::BookText::new(&told.title, &told.author, Some(&told.note))
            .map_err(|error| AppError::rule(&error))
    })?;
    let finished = Some(book.finished.trim())
        .filter(|year| !year.is_empty())
        .map(parsed)
        .transpose()?;
    let state = app_state()?;
    state
        .librarian
        .handle(SaveBook {
            actor: actor().await?,
            slug: book.slug.as_deref().map(parsed).transpose()?,
            passage: parsed(&book.passage)?,
            finished,
            texts,
        })
        .await
        .map_err(|error| failure(error, "save the book"))?;
    state.cache.forget(ContentTopic::Site);
    Ok(())
}

/// Removes a book; its passage stays among the quotes.
#[server]
pub(crate) async fn remove_book(slug: String) -> Result<(), AppError> {
    use site_application::commands::RemoveBook;
    use sk_kernel::{CommandHandler, ContentTopic};

    use super::parsed;
    use crate::features::site_pages::failure;
    use crate::server::session::{actor, app_state};

    let state = app_state()?;
    state
        .librarian
        .handle(RemoveBook {
            actor: actor().await?,
            slug: parsed(&slug)?,
        })
        .await
        .map_err(|error| failure(error, "remove the book"))?;
    state.cache.forget(ContentTopic::Site);
    Ok(())
}

/// Moves a book by one place.
#[server]
pub(crate) async fn move_book(slug: String, way: Way) -> Result<(), AppError> {
    use site_application::commands::MoveBook;
    use sk_kernel::{CommandHandler, ContentTopic};

    use super::parsed;
    use crate::features::site_pages::failure;
    use crate::server::session::{actor, app_state};

    let state = app_state()?;
    state
        .librarian
        .handle(MoveBook {
            actor: actor().await?,
            slug: parsed(&slug)?,
            towards: way.into(),
        })
        .await
        .map_err(|error| failure(error, "move the book"))?;
    state.cache.forget(ContentTopic::Site);
    Ok(())
}
