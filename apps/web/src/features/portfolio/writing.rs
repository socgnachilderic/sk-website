//! What the owner works on: every case study, drafts included, and the text
//! of one of them in the editor. The other parts of a case study (figures,
//! technologies, drawings, visibility) come from its import only.

#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use sk_document::Document;
use sk_kernel::Visibility;

/// A case study in the owner's list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct CaseStudyLineView {
    pub(crate) slug: String,
    /// Its title in the language asked.
    pub(crate) title: String,
    pub(crate) visibility: Visibility,
    /// `YYYY-MM`.
    pub(crate) started: String,
}

/// One language of a case study, as the editor opens it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct CaseStudyEditorView {
    pub(crate) slug: String,
    pub(crate) title: String,
    pub(crate) visibility: Visibility,
    pub(crate) body: Document,
    /// The drawings its text may show: name, SVG.
    pub(crate) drawings: Vec<(String, String)>,
}

/// Maps a refused or failed use case to the answer the browser gets.
#[cfg(feature = "ssr")]
fn failure(error: portfolio_application::PortfolioError, doing: &'static str) -> ServerFnError {
    use portfolio_application::PortfolioError;

    use crate::server::session;

    match error {
        PortfolioError::Denied(_) => {
            session::forbid();
            ServerFnError::new("only the owner edits case studies")
        }
        PortfolioError::Repository(error) => {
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

/// Every case study, drafts included, the latest started first, titled in
/// `language`.
#[server]
pub(crate) async fn list_owner_case_studies(
    language: String,
) -> Result<Vec<CaseStudyLineView>, ServerFnError> {
    use portfolio_application::queries::OwnerCaseStudies;
    use sk_kernel::QueryHandler;

    use crate::server::session::{actor, app_state};

    let language = self::language(&language)?;
    let lines = app_state()?
        .portfolio_desk
        .handle(OwnerCaseStudies {
            actor: actor().await?,
        })
        .await
        .map_err(|error| failure(error, "list the case studies"))?;
    Ok(lines
        .into_iter()
        .map(|line| CaseStudyLineView {
            title: line
                .titles
                .iter()
                .find(|(told, _)| *told == language)
                .or_else(|| line.titles.first())
                .map(|(_, title)| title.clone())
                .unwrap_or_default(),
            slug: line.slug.to_string(),
            visibility: line.visibility,
            started: line.started,
        })
        .collect())
}

/// One language of a case study for the editor, every section of it, or
/// `None` when there is none at that slug.
#[server]
pub(crate) async fn fetch_case_study_editor(
    slug: String,
    language: String,
) -> Result<Option<CaseStudyEditorView>, ServerFnError> {
    use portfolio_application::queries::EditCaseStudy;
    use sk_kernel::QueryHandler;

    use crate::server::session::{actor, app_state};

    let Ok(slug) = slug.parse() else {
        return Ok(None);
    };
    let case_study = app_state()?
        .portfolio_desk
        .handle(EditCaseStudy {
            actor: actor().await?,
            slug,
            language: self::language(&language)?,
        })
        .await
        .map_err(|error| failure(error, "open the case study"))?;
    Ok(case_study.map(|case_study| CaseStudyEditorView {
        slug: case_study.slug.to_string(),
        title: case_study.title,
        visibility: case_study.visibility,
        body: case_study.body,
        drawings: case_study.drawings,
    }))
}

/// Replaces the text of a case study in `language`. It is live at once:
/// readers' pages forget what they kept.
#[server(input = leptos::server_fn::codec::Json)]
pub(crate) async fn save_case_study(
    slug: String,
    language: String,
    body: Document,
) -> Result<(), ServerFnError> {
    use portfolio_application::commands::RewriteCaseStudy;
    use sk_kernel::{CommandHandler, ContentTopic};

    use crate::server::session::{actor, app_state};

    let body = body
        .checked()
        .map_err(|error| ServerFnError::new(error.to_string()))?;
    let slug = slug
        .parse()
        .map_err(|_| ServerFnError::new("not a case study's slug"))?;
    let state = app_state()?;
    state
        .portfolio_writer
        .handle(RewriteCaseStudy {
            actor: actor().await?,
            slug,
            language: self::language(&language)?,
            body,
        })
        .await
        .map_err(|error| failure(error, "save the case study"))?;
    state.cache.forget(ContentTopic::Portfolio);
    Ok(())
}
