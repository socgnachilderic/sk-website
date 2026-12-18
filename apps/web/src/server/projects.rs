//! The published projects as the résumé's presentations see them: the
//! portfolio's case studies, reached across contexts through the
//! [`ProjectDirectory`] port the resume context declares.

use std::sync::Arc;

use portfolio_application::queries::{ListCaseStudies, PortfolioQueryHandler};
use portfolio_infrastructure::postgres::PgPortfolioRepository;
use resume_application::presentation::{ProjectCard, ProjectDirectory};
use sk_kernel::{Actor, Language, QueryHandler, RepositoryError};

/// [`ProjectDirectory`] over the portfolio's queries, as a visitor sees
/// them: drafts are never offered.
#[derive(Debug, Clone)]
pub(crate) struct PortfolioProjects {
    portfolio: Arc<PortfolioQueryHandler<PgPortfolioRepository>>,
}

impl PortfolioProjects {
    pub(crate) fn new(portfolio: Arc<PortfolioQueryHandler<PgPortfolioRepository>>) -> Self {
        Self { portfolio }
    }
}

impl ProjectDirectory for PortfolioProjects {
    async fn published(&self, language: Language) -> Result<Vec<ProjectCard>, RepositoryError> {
        let list = self
            .portfolio
            .handle(ListCaseStudies {
                actor: Actor::Visitor,
                language,
                technology: None,
                kind: None,
            })
            .await
            .map_err(RepositoryError::storage)?;
        Ok(list
            .case_studies
            .into_iter()
            .map(|case_study| ProjectCard {
                slug: case_study.slug,
                title: case_study.title,
                tagline: case_study.tagline,
                started: case_study.started,
                technologies: case_study
                    .main_technologies
                    .into_iter()
                    .map(|technology| technology.name)
                    .collect(),
            })
            .collect())
    }
}
