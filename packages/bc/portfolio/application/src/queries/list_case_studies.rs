use std::collections::BTreeMap;

use portfolio_domain::{PortfolioRepository, ProjectKind, Slug};
use sk_kernel::{Actor, Language, QueryHandler};

use super::PortfolioQueryHandler;
use crate::dto::{summary, technology_dto};
use crate::{CaseStudyList, FacetDto, PortfolioError};

/// The projects, filtered by technology and by kind. A filter value that
/// names nothing simply matches nothing.
#[derive(Debug, Clone)]
pub struct ListCaseStudies {
    pub actor: Actor,
    pub language: Language,
    pub technology: Option<Slug>,
    pub kind: Option<ProjectKind>,
}

impl<R: PortfolioRepository> QueryHandler<ListCaseStudies> for PortfolioQueryHandler<R> {
    type Output = CaseStudyList;
    type Error = PortfolioError;

    async fn handle(&self, query: ListCaseStudies) -> Result<CaseStudyList, PortfolioError> {
        let visible = self.visible(&query.actor).await?;
        let technologies = self.portfolio.technologies().await?;

        let mut used: BTreeMap<&Slug, usize> = BTreeMap::new();
        let mut kinds: BTreeMap<ProjectKind, usize> = BTreeMap::new();

        for case_study in &visible {
            for technology in case_study.technologies() {
                *used.entry(&technology.technology).or_default() += 1;
            }

            *kinds.entry(case_study.kind()).or_default() += 1;
        }

        let mut technology_facets: Vec<FacetDto> = used
            .into_iter()
            .map(|(slug, count)| {
                let technology = technology_dto(&technologies, slug);
                FacetDto {
                    slug: technology.slug,
                    name: technology.name,
                    count,
                }
            })
            .collect();
        technology_facets.sort_by(|a, b| {
            b.count
                .cmp(&a.count)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });

        let case_studies = visible
            .iter()
            .filter(|case_study| {
                query
                    .technology
                    .as_ref()
                    .is_none_or(|technology| case_study.uses(technology))
                    && query.kind.is_none_or(|kind| case_study.kind() == kind)
            })
            .map(|case_study| summary(case_study, query.language, &technologies))
            .collect();

        Ok(CaseStudyList {
            case_studies,
            technologies: technology_facets,
            kinds: kinds
                .into_iter()
                .map(|(kind, count)| FacetDto {
                    slug: kind.code().to_owned(),
                    name: kind.code().to_owned(),
                    count,
                })
                .collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use sk_kernel::Visibility;

    use super::*;
    use crate::testing::{InMemoryPortfolio, owner, with};

    fn list(technology: Option<&str>, kind: Option<ProjectKind>, actor: Actor) -> ListCaseStudies {
        ListCaseStudies {
            actor,
            language: Language::English,
            technology: technology.map(|slug| slug.parse().expect("a slug")),
            kind,
        }
    }

    async fn portfolio() -> Arc<InMemoryPortfolio> {
        with(&[
            ("sk-website", &["rust", "leptos", "sql"], Visibility::Public),
            ("maduka", &["kotlin", "spring", "sql"], Visibility::Public),
            ("draft", &["rust", "axum", "sql"], Visibility::Private),
        ])
        .await
    }

    #[tokio::test]
    async fn a_visitor_sees_the_published_ones_and_their_facets() {
        let handler = PortfolioQueryHandler::new(portfolio().await);

        let list = handler
            .handle(list(None, None, Actor::Visitor))
            .await
            .expect("list");

        let slugs: Vec<&str> = list.case_studies.iter().map(|c| c.slug.as_str()).collect();
        assert_eq!(slugs.len(), 2);
        assert!(!slugs.contains(&"draft"));
        assert_eq!(list.technologies[0].slug, "sql");
        assert_eq!(list.technologies[0].count, 2);
        assert!(!list.technologies.iter().any(|facet| facet.slug == "axum"));
    }

    #[tokio::test]
    async fn the_owner_sees_drafts_too() {
        let handler = PortfolioQueryHandler::new(portfolio().await);

        let list = handler
            .handle(list(Some("rust"), None, owner()))
            .await
            .expect("list");

        assert_eq!(list.case_studies.len(), 2);
        assert!(
            list.case_studies
                .iter()
                .any(|c| c.visibility == Visibility::Private)
        );
    }

    #[tokio::test]
    async fn filters_by_technology_and_kind() {
        let handler = PortfolioQueryHandler::new(portfolio().await);

        let by_technology = handler
            .handle(list(Some("kotlin"), None, Actor::Visitor))
            .await
            .expect("list");
        let nothing = handler
            .handle(list(Some("cobol"), None, Actor::Visitor))
            .await
            .expect("list");
        let by_kind = handler
            .handle(list(None, Some(ProjectKind::Client), Actor::Visitor))
            .await
            .expect("list");

        assert_eq!(by_technology.case_studies.len(), 1);
        assert_eq!(nothing.case_studies, []);
        assert!(!nothing.technologies.is_empty(), "the filter values stay");
        assert_eq!(by_kind.case_studies, []);
    }
}
