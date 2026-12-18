#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

use leptos::prelude::*;

use super::{CaseStudiesView, CaseStudyView, TechnologyView};

#[cfg(feature = "ssr")]
fn language(code: &str) -> Result<sk_kernel::Language, ServerFnError> {
    code.parse()
        .map_err(|error: sk_kernel::UnknownLanguage| ServerFnError::new(error.to_string()))
}

#[cfg(feature = "ssr")]
fn failed(error: &portfolio_application::PortfolioError) -> ServerFnError {
    tracing::error!(?error, "cannot read the portfolio");
    ServerFnError::new("cannot read the portfolio")
}

/// The projects in a language of the site (`fr`, `en`), filtered by the
/// slug of a technology and a kind (`personal`, `client`, `employer`). A
/// filter value that names nothing matches nothing.
#[server]
pub(crate) async fn fetch_case_studies(
    language: String,
    technology: Option<String>,
    kind: Option<String>,
) -> Result<CaseStudiesView, ServerFnError> {
    use portfolio_application::queries::ListCaseStudies;
    use portfolio_domain::{ProjectKind, Slug};
    use sk_kernel::QueryHandler;

    use crate::server::session::{actor, app_state};

    let technology = technology.map(|value| value.parse::<Slug>()).transpose();
    let kind = kind.map(|value| value.parse::<ProjectKind>()).transpose();
    // A value that cannot be one still filters: it matches nothing.
    let valid = technology.is_ok() && kind.is_ok();
    let mut list = app_state()?
        .portfolio
        .handle(ListCaseStudies {
            actor: actor().await?,
            language: self::language(&language)?,
            technology: technology.ok().flatten(),
            kind: kind.ok().flatten(),
        })
        .await
        .map_err(|error| failed(&error))?;
    if !valid {
        list.case_studies.clear();
    }
    Ok(list.into())
}

/// A whole case study, or `None` when there is none the reader may see.
#[server]
pub(crate) async fn fetch_case_study(
    language: String,
    slug: String,
) -> Result<Option<CaseStudyView>, ServerFnError> {
    use portfolio_application::queries::GetCaseStudy;
    use sk_kernel::QueryHandler;

    use crate::server::session::{actor, app_state};

    let Ok(slug) = slug.parse() else {
        return Ok(None);
    };
    let case_study = app_state()?
        .portfolio
        .handle(GetCaseStudy {
            actor: actor().await?,
            language: self::language(&language)?,
            slug,
        })
        .await
        .map_err(|error| failed(&error))?;
    Ok(case_study.map(CaseStudyView::from))
}

/// A technology, the projects that use it and the résumé's skill for it,
/// or `None` when it does not exist.
#[server]
pub(crate) async fn fetch_technology(
    language: String,
    slug: String,
) -> Result<Option<TechnologyView>, ServerFnError> {
    use portfolio_application::queries::GetTechnology;
    use resume_application::catalogue::GetResume;
    use sk_kernel::QueryHandler;

    use crate::server::session::{actor, app_state};

    let Ok(slug) = slug.parse() else {
        return Ok(None);
    };
    let state = app_state()?;
    let language = self::language(&language)?;
    let Some(technology) = state
        .portfolio
        .handle(GetTechnology {
            actor: actor().await?,
            language,
            slug,
        })
        .await
        .map_err(|error| failed(&error))?
    else {
        return Ok(None);
    };
    // Without the résumé the page still reads, without its link.
    let resume = state
        .get_resume
        .handle(GetResume {
            language,
            angle: None,
        })
        .await
        .inspect_err(|error| tracing::error!(?error, "cannot read the résumé"))
        .unwrap_or_default();
    let mut view = TechnologyView::from(technology);
    view.skill = resume
        .skill_groups
        .into_iter()
        .flat_map(|group| group.skills)
        .find(|skill| skill.technology.as_deref() == Some(view.technology.slug.as_str()))
        .map(|skill| skill.slug);
    Ok(Some(view))
}
