use portfolio_domain::{PortfolioRepository, Slug};
use sk_kernel::{Actor, Language, QueryHandler};

use super::PortfolioQueryHandler;
use crate::dto::summary;
use crate::{PortfolioError, TechnologyDto, TechnologyPage};

/// A technology and the projects the reader may see that use it, or `None`
/// when no such technology exists.
#[derive(Debug, Clone)]
pub struct GetTechnology {
    pub actor: Actor,
    pub language: Language,
    pub slug: Slug,
}

impl<R: PortfolioRepository> QueryHandler<GetTechnology> for PortfolioQueryHandler<R> {
    type Output = Option<TechnologyPage>;
    type Error = PortfolioError;

    async fn handle(&self, query: GetTechnology) -> Result<Option<TechnologyPage>, PortfolioError> {
        let technologies = self.portfolio.technologies().await?;

        let Some(technology) = technologies
            .iter()
            .find(|technology| technology.slug() == &query.slug)
        else {
            return Ok(None);
        };

        let case_studies = self
            .visible(&query.actor)
            .await?
            .iter()
            .filter(|case_study| case_study.uses(&query.slug))
            .map(|case_study| summary(case_study, query.language, &technologies))
            .collect();
        Ok(Some(TechnologyPage {
            technology: TechnologyDto::from(technology),
            case_studies,
        }))
    }
}

#[cfg(test)]
mod tests {
    use sk_kernel::Visibility;

    use super::*;
    use crate::testing::with;

    #[tokio::test]
    async fn a_technology_leads_to_its_projects() {
        let handler = PortfolioQueryHandler::new(
            with(&[
                ("sk-website", &["rust", "leptos", "sql"], Visibility::Public),
                ("maduka", &["kotlin", "spring", "sql"], Visibility::Public),
            ])
            .await,
        );

        let page = handler
            .handle(GetTechnology {
                actor: Actor::Visitor,
                language: Language::English,
                slug: "sql".parse().expect("a slug"),
            })
            .await
            .expect("read")
            .expect("a technology");

        assert_eq!(page.technology.name, "Sql");
        assert_eq!(page.case_studies.len(), 2);
    }
}
