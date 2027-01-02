//! What the owner works on: every case study, drafts included, and one of
//! them whole, every section of it, for the editor.

use portfolio_domain::{PortfolioRepository, Slug};
use sk_kernel::{Actor, Grant, Language, QueryHandler};

use super::PortfolioQueryHandler;
use crate::{CaseStudyLine, EditableCaseStudy, PortfolioError, TechnologyDto};

/// Every case study, the latest started first.
#[derive(Debug, Clone)]
pub struct OwnerCaseStudies {
    pub actor: Actor,
}

/// Every technology, by name, for a text to point at one.
#[derive(Debug, Clone)]
pub struct OwnerTechnologies {
    pub actor: Actor,
}

/// One language of a case study, whole, or `None` when there is none at
/// that slug.
#[derive(Debug, Clone)]
pub struct EditCaseStudy {
    pub actor: Actor,
    pub slug: Slug,
    pub language: Language,
}

impl<R: PortfolioRepository> QueryHandler<OwnerCaseStudies> for PortfolioQueryHandler<R> {
    type Output = Vec<CaseStudyLine>;
    type Error = PortfolioError;

    async fn handle(&self, query: OwnerCaseStudies) -> Result<Vec<CaseStudyLine>, PortfolioError> {
        query.actor.require(Grant::Owner)?;
        Ok(self
            .visible(&query.actor)
            .await?
            .into_iter()
            .map(|case_study| CaseStudyLine {
                titles: case_study
                    .translations()
                    .iter()
                    .map(|(language, translation)| (*language, translation.title().to_owned()))
                    .collect(),
                visibility: case_study.visibility(),
                started: case_study.period().start().to_string(),
                client_project: case_study.client_project(),
                slug: case_study.slug().clone(),
            })
            .collect())
    }
}

impl<R: PortfolioRepository> QueryHandler<OwnerTechnologies> for PortfolioQueryHandler<R> {
    type Output = Vec<TechnologyDto>;
    type Error = PortfolioError;

    async fn handle(&self, query: OwnerTechnologies) -> Result<Vec<TechnologyDto>, PortfolioError> {
        query.actor.require(Grant::Owner)?;
        let mut technologies: Vec<TechnologyDto> = self
            .portfolio
            .technologies()
            .await?
            .iter()
            .map(TechnologyDto::from)
            .collect();
        technologies.sort_by_key(|technology| technology.name.to_lowercase());
        Ok(technologies)
    }
}

impl<R: PortfolioRepository> QueryHandler<EditCaseStudy> for PortfolioQueryHandler<R> {
    type Output = Option<EditableCaseStudy>;
    type Error = PortfolioError;

    async fn handle(
        &self,
        query: EditCaseStudy,
    ) -> Result<Option<EditableCaseStudy>, PortfolioError> {
        query.actor.require(Grant::Owner)?;

        let Some(case_study) = self.portfolio.find_case_study(&query.slug).await? else {
            return Ok(None);
        };

        let translation = case_study.translation(query.language);
        Ok(Some(EditableCaseStudy {
            slug: case_study.slug().clone(),
            title: translation.title().to_owned(),
            visibility: case_study.visibility(),
            body: translation.body().clone(),
            drawings: case_study
                .diagrams()
                .iter()
                .map(|diagram| {
                    (
                        diagram.name().to_string(),
                        diagram.svg().as_str().to_owned(),
                    )
                })
                .collect(),
        }))
    }
}

#[cfg(test)]
mod tests {
    use sk_kernel::Visibility;

    use super::*;
    use crate::testing::{owner, recruiter, with};

    #[tokio::test]
    async fn the_owner_lists_drafts_and_opens_every_section() {
        let handler = PortfolioQueryHandler::new(
            with(&[
                ("booking", &["rust", "leptos", "sql"], Visibility::Public),
                ("draft", &["rust", "leptos", "sql"], Visibility::Private),
            ])
            .await,
        );

        let lines = handler
            .handle(OwnerCaseStudies { actor: owner() })
            .await
            .expect("listed");
        let opened = handler
            .handle(EditCaseStudy {
                actor: owner(),
                slug: "booking".parse().expect("a slug"),
                language: Language::French,
            })
            .await
            .expect("read")
            .expect("found");
        let refused = handler
            .handle(OwnerCaseStudies { actor: recruiter() })
            .await;

        assert_eq!(lines.len(), 2);
        // The section kept for recruiters is there too.
        assert_eq!(opened.body.blocks().len(), 2);
        assert!(matches!(refused, Err(PortfolioError::Denied(_))));
    }
}
