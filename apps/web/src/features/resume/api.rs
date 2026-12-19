#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

use leptos::prelude::*;

use super::ResumeView;

/// The résumé in a language of the site (`fr`, `en`), told from `angle`
/// when an item was written for it. Its technologies lead to the projects
/// that show them.
#[server]
pub(crate) async fn fetch_resume(
    language: String,
    angle: Option<String>,
) -> Result<ResumeView, ServerFnError> {
    use std::collections::HashMap;

    use portfolio_application::queries::ListCaseStudies;
    use resume_application::catalogue::GetResume;
    use sk_kernel::{Language, QueryHandler, UnknownLanguage};

    use super::model::Technologies;
    use crate::server::session::{actor, app_state};

    let language: Language = language
        .parse()
        .map_err(|error: UnknownLanguage| ServerFnError::new(error.to_string()))?;
    let state = app_state()?;
    let reader = actor().await?;
    let resume = state
        .get_resume
        .handle(GetResume {
            language,
            angle: angle.as_deref().and_then(|angle| angle.parse().ok()),
        })
        .await
        .map_err(|error| {
            tracing::error!(?error, "cannot read the résumé");
            ServerFnError::new("cannot read the résumé")
        })?;
    // Without the portfolio the résumé still reads, unlinked.
    let projects = state
        .portfolio
        .handle(ListCaseStudies {
            actor: reader.clone(),
            language,
            technology: None,
            kind: None,
        })
        .await
        .inspect_err(|error| tracing::error!(?error, "cannot read the portfolio"))
        .ok();
    let facets = projects.map(|list| list.technologies).unwrap_or_default();
    let technologies = Technologies {
        shown: facets.iter().map(|facet| facet.slug.clone()).collect(),
        names: facets
            .into_iter()
            .map(|facet| (facet.slug, facet.name))
            .collect::<HashMap<_, _>>(),
    };
    let mut view = ResumeView::new(resume, technologies, angle);
    view.phone = crate::server::owner::phone(&state, &reader).await;
    Ok(view)
}
