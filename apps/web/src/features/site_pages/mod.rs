//! The site's own pages as the owner writes them: the lines of the home and
//! method pages they rewrite, and the pages they tell as documents (about,
//! services).

mod api;
mod model;
mod spots;

use leptos::prelude::*;

#[cfg(feature = "ssr")]
pub(crate) use api::failure;
pub(crate) use api::{
    fetch_page, fetch_page_editor, fetch_site_words, list_owner_pages, publish_page, rewrite_copy,
    save_page,
};
pub(crate) use model::{
    PageEditorView, PageLineView, PageView, SiteWords, WrittenLine, WrittenPage,
};
pub(crate) use spots::{CopyPage, Part, Spot, SpotGroup};

use crate::i18n::Locale;
use crate::shared::error::AppError;

/// The owner's words, read once per page load, in both languages so that
/// changing language asks for nothing. Pages wait for them (`WithOwner`),
/// then read them as plain values.
#[derive(Clone, Copy)]
pub(crate) struct SiteCopy {
    reading: OnceResource<Result<SiteWords, AppError>>,
    words: RwSignal<Option<SiteWords>>,
}

impl SiteCopy {
    pub(crate) fn provide() {
        provide_context(Self {
            reading: OnceResource::new_blocking(fetch_site_words()),
            words: RwSignal::new(None),
        });
    }

    pub(crate) fn use_copy() -> Self {
        expect_context()
    }

    /// Waits for the owner's words. Were they not to come, the pages say
    /// what the site says.
    pub(crate) async fn ready(self) {
        let read = self.reading.await;

        if self.words.with_untracked(Option::is_none) {
            self.words.set(Some(read.unwrap_or_default()));
        }
    }

    /// What `spot` says in `locale`.
    pub(crate) fn text(self, spot: Spot, locale: Locale) -> String {
        self.words.with(|words| {
            words.as_ref().map_or_else(
                || spot.standard(locale).to_owned(),
                |words| words.text(spot, locale),
            )
        })
    }

    pub(crate) fn is_published(self, page: WrittenPage) -> bool {
        self.words.with(|words| {
            words
                .as_ref()
                .is_some_and(|words| words.pages.contains(&page))
        })
    }

    /// Whether there is a testimonial to read.
    pub(crate) fn has_testimonials(self) -> bool {
        self.words
            .with(|words| words.as_ref().is_some_and(|words| words.testimonials))
    }

    /// Reads them again, once the owner changed them.
    pub(crate) async fn refresh(self) {
        if let Ok(words) = fetch_site_words().await {
            self.words.try_set(Some(words));
        }
    }
}
