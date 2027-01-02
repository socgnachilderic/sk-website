#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

use leptos::prelude::*;
use sk_document::Document;

use super::model::{PageEditorView, PageLineView, PageView, SiteWords, WrittenLine, WrittenPage};
use crate::i18n::Locale;
use crate::shared::error::AppError;

#[cfg(feature = "ssr")]
impl From<WrittenPage> for site_domain::PageName {
    fn from(page: WrittenPage) -> Self {
        match page {
            WrittenPage::About => Self::About,
            WrittenPage::Services => Self::Services,
        }
    }
}

#[cfg(feature = "ssr")]
impl From<site_domain::PageName> for WrittenPage {
    fn from(name: site_domain::PageName) -> Self {
        match name {
            site_domain::PageName::About => Self::About,
            site_domain::PageName::Services => Self::Services,
        }
    }
}

/// Maps a refused or failed use case of the site context to the answer the
/// browser gets.
#[cfg(feature = "ssr")]
pub(crate) fn failure(error: site_application::SiteError, doing: &'static str) -> AppError {
    use site_application::SiteError;

    use crate::shared::error::Refusal;

    match error {
        SiteError::Denied(_) => AppError::forbidden(),
        SiteError::Unknown(_) => AppError::not_found(),
        SiteError::QuoteInUse { book } => AppError::refused(Refusal::InUse(book)),
        SiteError::Figure(problem) => AppError::figure(problem),
        SiteError::Repository(error) => AppError::failed(&error, doing),
        refused => AppError::rule(&refused),
    }
}

/// The lines the owner rewrote and the pages they published.
#[server]
pub(crate) async fn fetch_site_words() -> Result<SiteWords, AppError> {
    use client_application::ListTestimonials;
    use site_application::queries::{GetCopy, PublishedPages};
    use sk_kernel::QueryHandler;

    use crate::server::session::app_state;

    let state = app_state()?;
    let lines = state
        .pages
        .handle(GetCopy)
        .await
        .map_err(|error| failure(error, "read the site's copy"))?;
    let pages = state
        .pages
        .handle(PublishedPages)
        .await
        .map_err(|error| failure(error, "list the published pages"))?;
    let testimonials = state
        .testimonials
        .handle(ListTestimonials)
        .await
        .map_err(|error| AppError::failed(&error, "list the testimonials"))?;
    Ok(SiteWords {
        lines: lines
            .into_iter()
            .map(|line| WrittenLine {
                spot: line.spot,
                language: line.language.into(),
                text: line.text,
            })
            .collect(),
        pages: pages.into_iter().map(WrittenPage::from).collect(),
        testimonials: !testimonials.is_empty(),
    })
}

/// A page told as a document; `None` until it is published.
#[server]
pub(crate) async fn fetch_page(
    page: WrittenPage,
    language: Locale,
) -> Result<Option<PageView>, AppError> {
    use site_application::queries::GetPage;
    use sk_document::ContentKind;
    use sk_kernel::QueryHandler;

    use crate::features::document::{name_technologies, shown_blocks};
    use crate::server::session::{actor, app_state};

    let state = app_state()?;
    let told = state
        .pages
        .handle(GetPage {
            name: page.into(),
            language: language.into(),
        })
        .await
        .map_err(|error| failure(error, "read the page"))?;

    let Some(told) = told else {
        return Ok(None);
    };

    let mut blocks = shown_blocks(&told.body, ContentKind::Pages, |_| None);
    name_technologies(&mut blocks, &state, &actor().await?, language).await;
    Ok(Some(PageView {
        blocks,
        title: told.title,
        lede: told.lede,
    }))
}

/// Rewrites lines of the home or method page. A line that says what the
/// site says, or nothing, goes back to the site's.
#[server(input = leptos::server_fn::codec::Json)]
pub(crate) async fn rewrite_copy(
    /// `home` or `method`.
    page: String,
    lines: Vec<WrittenLine>,
) -> Result<(), AppError> {
    use site_application::commands::RewriteCopy;
    use sk_kernel::{CommandHandler, ContentTopic};

    use super::spots::CopyPage;
    use crate::server::session::{actor, app_state};

    let page = [CopyPage::Home, CopyPage::Method]
        .into_iter()
        .find(|known| known.code() == page)
        .ok_or_else(AppError::not_found)?;
    let lines = lines
        .into_iter()
        .map(|line| {
            let spot = page
                .spots()
                .find(|spot| spot.key() == line.spot)
                .ok_or_else(AppError::not_found)?;
            let text = line.text.trim();
            let own = !text.is_empty() && text != spot.standard(line.language);
            let name = spot.key().parse().map_err(|error| AppError::rule(&error))?;
            Ok((name, line.language.into(), own.then(|| text.to_owned())))
        })
        .collect::<Result<Vec<_>, AppError>>()?;
    let state = app_state()?;
    state
        .page_writer
        .handle(RewriteCopy {
            actor: actor().await?,
            page: page.code().to_owned(),
            lines,
        })
        .await
        .map_err(|error| failure(error, "rewrite the copy"))?;
    state.cache.forget(ContentTopic::Site);
    Ok(())
}

/// The pages told as documents, published or not.
#[server]
pub(crate) async fn list_owner_pages() -> Result<Vec<PageLineView>, AppError> {
    use site_application::queries::OwnerPages;
    use sk_kernel::QueryHandler;

    use crate::server::session::{actor, app_state};

    let pages = app_state()?
        .pages_desk
        .handle(OwnerPages {
            actor: actor().await?,
        })
        .await
        .map_err(|error| failure(error, "list the pages"))?;
    Ok(pages.iter().map(line).collect())
}

#[cfg(feature = "ssr")]
fn line(page: &site_application::OwnerPageDto) -> PageLineView {
    PageLineView {
        page: page.name.into(),
        published: page.published,
        languages: page
            .texts
            .iter()
            .map(|(language, _)| (*language).into())
            .collect(),
    }
}

/// One language of a page for the editor, blank when it is not written yet.
#[server]
pub(crate) async fn fetch_page_editor(
    page: WrittenPage,
    language: Locale,
) -> Result<PageEditorView, AppError> {
    use site_application::queries::OwnerPages;
    use sk_document::Block;
    use sk_kernel::QueryHandler;

    use crate::server::session::{actor, app_state};

    let blank = || {
        Document::new(vec![Block::Paragraph {
            children: Vec::new(),
        }])
        .map_err(|error| AppError::failed(&error, "open a blank page"))
    };
    let pages = app_state()?
        .pages_desk
        .handle(OwnerPages {
            actor: actor().await?,
        })
        .await
        .map_err(|error| failure(error, "open the page"))?;
    let told = pages
        .into_iter()
        .find(|told| told.name == page.into())
        .ok_or_else(AppError::not_found)?;
    let line = line(&told);
    let text = told
        .texts
        .into_iter()
        .find(|(told, _)| *told == language.into())
        .map(|(_, text)| text);
    Ok(match text {
        Some(text) => PageEditorView {
            line,
            title: text.title,
            lede: text.lede.unwrap_or_default(),
            body: text.body,
        },
        None => PageEditorView {
            line,
            title: String::new(),
            lede: String::new(),
            body: blank()?,
        },
    })
}

/// Replaces a page's text in one language; live at once when published.
#[server(input = leptos::server_fn::codec::Json)]
pub(crate) async fn save_page(
    page: WrittenPage,
    language: Locale,
    title: String,
    lede: String,
    body: Document,
) -> Result<(), AppError> {
    use site_application::commands::WritePage;
    use sk_kernel::{CommandHandler, ContentTopic};

    use crate::server::session::{actor, app_state};

    let body = body.checked().map_err(|error| AppError::rule(&error))?;
    let state = app_state()?;
    state
        .page_writer
        .handle(WritePage {
            actor: actor().await?,
            name: page.into(),
            language: language.into(),
            title,
            lede: Some(lede),
            body,
        })
        .await
        .map_err(|error| failure(error, "save the page"))?;
    state.cache.forget(ContentTopic::Site);
    Ok(())
}

/// Opens a page to readers, or takes it back.
#[server]
pub(crate) async fn publish_page(page: WrittenPage, published: bool) -> Result<(), AppError> {
    use site_application::commands::PublishPage;
    use sk_kernel::{CommandHandler, ContentTopic};

    use crate::server::session::{actor, app_state};

    let state = app_state()?;
    state
        .page_writer
        .handle(PublishPage {
            actor: actor().await?,
            name: page.into(),
            published,
        })
        .await
        .map_err(|error| failure(error, "publish the page"))?;
    state.cache.forget(ContentTopic::Site);
    Ok(())
}
