//! What the owner works on: the list of articles, one article in the editor,
//! and the server functions that write it. Every use case checks the
//! owner's grant itself; a refusal answers `403 Forbidden`.

#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use sk_document::Document;

use crate::shared::i18n::{Date, Moment};

/// Where one language of an article stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Standing {
    /// Never published: the owner alone reads it.
    Draft,
    /// Published, with changes readers do not have yet.
    Changed,
    /// Published as it stands.
    Published,
}

/// An article in the owner's list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ArticleLineView {
    pub(crate) id: String,
    /// Its title in the language asked, else in the other one.
    pub(crate) title: String,
    /// `(language, standing)` of each language it is told in.
    pub(crate) languages: Vec<(String, Standing)>,
    pub(crate) written: Moment,
    pub(crate) featured: bool,
}

/// One language of an article, as the editor opens it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct VersionView {
    pub(crate) language: String,
    pub(crate) slug: String,
    pub(crate) title: String,
    pub(crate) summary: String,
    pub(crate) body: Document,
    pub(crate) published: Option<Date>,
    pub(crate) standing: Standing,
}

/// An article as the editor opens it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct ArticleEditorView {
    pub(crate) id: String,
    pub(crate) versions: Vec<VersionView>,
}

/// What saving a draft settled: the address of the version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SavedView {
    pub(crate) slug: String,
}

#[cfg(feature = "ssr")]
fn standing(published: bool, changed: bool) -> Standing {
    match (published, changed) {
        (false, _) => Standing::Draft,
        (true, true) => Standing::Changed,
        (true, false) => Standing::Published,
    }
}

/// Maps a refused or failed use case to the answer the browser gets.
#[cfg(feature = "ssr")]
fn failure(error: blog_application::BlogError, doing: &'static str) -> ServerFnError {
    use blog_application::BlogError;

    use crate::server::session;

    match error {
        BlogError::Denied(_) => {
            session::forbid();
            ServerFnError::new("only the owner writes articles")
        }
        BlogError::Repository(error) => {
            tracing::error!(?error, "cannot {doing}");
            ServerFnError::new(format!("cannot {doing}"))
        }
        refused => {
            if let Some(response) = use_context::<leptos_axum::ResponseOptions>() {
                response.set_status(axum::http::StatusCode::UNPROCESSABLE_ENTITY);
            }
            ServerFnError::new(refused.to_string())
        }
    }
}

#[cfg(feature = "ssr")]
fn language(code: &str) -> Result<sk_kernel::Language, ServerFnError> {
    code.parse()
        .map_err(|error: sk_kernel::UnknownLanguage| ServerFnError::new(error.to_string()))
}

#[cfg(feature = "ssr")]
fn article_id(id: &str) -> Result<uuid::Uuid, ServerFnError> {
    id.parse()
        .map_err(|_| ServerFnError::new("not an article's identifier"))
}

/// Readers' pages and the owner's previews forget what they kept.
#[cfg(feature = "ssr")]
fn forget() -> Result<(), ServerFnError> {
    crate::server::session::app_state()?
        .cache
        .forget(sk_kernel::ContentTopic::Blog);
    Ok(())
}

/// Every article, drafts included, the latest written first, titled in
/// `language` when they are told in it.
#[server]
pub(crate) async fn list_owner_articles(
    language: String,
) -> Result<Vec<ArticleLineView>, ServerFnError> {
    use blog_application::queries::OwnerArticles;
    use sk_kernel::QueryHandler;

    use crate::server::session::{actor, app_state};

    let language = self::language(&language)?;
    let lines = app_state()?
        .blog_desk
        .handle(OwnerArticles {
            actor: actor().await?,
        })
        .await
        .map_err(|error| failure(error, "list the articles"))?;
    Ok(lines
        .into_iter()
        .map(|line| {
            let title = line
                .versions
                .iter()
                .find(|version| version.language == language)
                .or_else(|| line.versions.first())
                .map(|version| version.title.clone())
                .unwrap_or_default();
            ArticleLineView {
                id: line.id.to_string(),
                title,
                languages: line
                    .versions
                    .iter()
                    .map(|version| {
                        (
                            version.language.code().to_owned(),
                            standing(version.published.is_some(), version.changed),
                        )
                    })
                    .collect(),
                written: line.written.into(),
                featured: line.featured,
            }
        })
        .collect())
}

/// Starts an article in `language`, then answers its identifier.
#[server]
pub(crate) async fn create_article(
    title: String,
    language: String,
) -> Result<String, ServerFnError> {
    use blog_application::commands::CreateArticle;
    use sk_kernel::CommandHandler;

    use crate::server::session::{actor, app_state};

    let id = app_state()?
        .blog_writer
        .handle(CreateArticle {
            actor: actor().await?,
            language: self::language(&language)?,
            title,
        })
        .await
        .map_err(|error| failure(error, "create the article"))?;
    forget()?;
    Ok(id.to_string())
}

/// One article for the editor, or `None` when there is none with that id.
#[server]
pub(crate) async fn fetch_article_editor(
    id: String,
) -> Result<Option<ArticleEditorView>, ServerFnError> {
    use blog_application::queries::EditArticle;
    use sk_kernel::QueryHandler;

    use crate::server::session::{actor, app_state};

    let Ok(id) = article_id(&id) else {
        return Ok(None);
    };
    let article = app_state()?
        .blog_desk
        .handle(EditArticle {
            actor: actor().await?,
            id,
        })
        .await
        .map_err(|error| failure(error, "open the article"))?;
    Ok(article.map(|article| ArticleEditorView {
        id: article.id.to_string(),
        versions: article
            .versions
            .into_iter()
            .map(|version| VersionView {
                language: version.language.code().to_owned(),
                slug: version.slug.to_string(),
                title: version.title,
                summary: version.summary,
                body: version.body,
                published: version.published.map(Into::into),
                standing: standing(version.published.is_some(), version.changed),
            })
            .collect(),
    }))
}

/// Saves the draft of an article in `language`; readers keep what was
/// published.
#[server(input = leptos::server_fn::codec::Json)]
pub(crate) async fn save_article(
    id: String,
    language: String,
    title: String,
    summary: String,
    body: Document,
) -> Result<SavedView, ServerFnError> {
    use blog_application::commands::WriteDraft;
    use sk_kernel::CommandHandler;

    use crate::server::session::{actor, app_state};

    let body = body
        .checked()
        .map_err(|error| ServerFnError::new(error.to_string()))?;
    let written = app_state()?
        .blog_writer
        .handle(WriteDraft {
            actor: actor().await?,
            id: article_id(&id)?,
            language: self::language(&language)?,
            slug: None,
            title,
            summary,
            body,
        })
        .await
        .map_err(|error| failure(error, "save the article"))?;
    forget()?;
    Ok(SavedView {
        slug: written.slug.to_string(),
    })
}

/// Hands readers the draft of an article in `language`, or takes it back
/// from them when `published` is false.
#[server]
pub(crate) async fn publish_article(
    id: String,
    language: String,
    published: bool,
) -> Result<(), ServerFnError> {
    use blog_application::commands::{PublishVersion, UnpublishVersion};
    use sk_kernel::CommandHandler;

    use crate::server::session::{actor, app_state};

    let (actor, id, language) = (actor().await?, article_id(&id)?, self::language(&language)?);
    let writer = app_state()?.blog_writer;
    if published {
        writer
            .handle(PublishVersion {
                actor,
                id,
                language,
            })
            .await
    } else {
        writer
            .handle(UnpublishVersion {
                actor,
                id,
                language,
            })
            .await
    }
    .map_err(|error| failure(error, "publish the article"))?;
    forget()
}
