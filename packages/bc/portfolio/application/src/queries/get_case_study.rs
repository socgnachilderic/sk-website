use portfolio_domain::{PortfolioRepository, Slug};
use sk_kernel::{Actor, Language, QueryHandler};

use super::PortfolioQueryHandler;
use crate::dto::whole;
use crate::{CaseStudyDto, PortfolioError};

/// A whole case study, or `None` when there is none the reader may see.
#[derive(Debug, Clone)]
pub struct GetCaseStudy {
    pub actor: Actor,
    pub language: Language,
    pub slug: Slug,
}

impl<R: PortfolioRepository> QueryHandler<GetCaseStudy> for PortfolioQueryHandler<R> {
    type Output = Option<CaseStudyDto>;
    type Error = PortfolioError;

    async fn handle(&self, query: GetCaseStudy) -> Result<Option<CaseStudyDto>, PortfolioError> {
        let Some(case_study) = self.portfolio.find_case_study(&query.slug).await? else {
            return Ok(None);
        };

        if !case_study.visibility().admits(&query.actor) {
            return Ok(None);
        }

        let technologies = self.portfolio.technologies().await?;
        Ok(Some(whole(
            &case_study,
            query.language,
            &technologies,
            &query.actor,
        )))
    }
}

#[cfg(test)]
mod tests {
    use sk_kernel::Visibility;

    use super::*;
    use crate::testing::{owner, recruiter, with};

    fn get(slug: &str, actor: Actor) -> GetCaseStudy {
        GetCaseStudy {
            actor,
            language: Language::French,
            slug: slug.parse().expect("a slug"),
        }
    }

    #[tokio::test]
    async fn a_draft_is_the_owner_s_only() {
        let handler = PortfolioQueryHandler::new(
            with(&[("draft", &["rust", "leptos", "sql"], Visibility::Private)]).await,
        );

        let visitor = handler
            .handle(get("draft", Actor::Visitor))
            .await
            .expect("read");
        let owner = handler.handle(get("draft", owner())).await.expect("read");

        assert!(visitor.is_none());
        let owner = owner.expect("the owner reads the draft");
        assert_eq!(owner.summary.visibility, sk_kernel::Visibility::Private);
        assert_eq!(owner.technologies.len(), 3);
        assert_eq!(owner.summary.main_technologies[0].name, "Rust");
    }

    #[tokio::test]
    async fn a_restricted_case_study_and_section_reach_recruiters_only() {
        let handler = PortfolioQueryHandler::new(
            with(&[
                ("public", &["rust", "leptos", "sql"], Visibility::Public),
                (
                    "reserved",
                    &["rust", "leptos", "sql"],
                    Visibility::Restricted,
                ),
            ])
            .await,
        );
        let sections = |dto: Option<CaseStudyDto>| dto.expect("readable").body.blocks().len();

        let visitor = handler
            .handle(get("reserved", Actor::Visitor))
            .await
            .expect("read");
        let public = handler
            .handle(get("public", Actor::Visitor))
            .await
            .expect("read");
        let reserved = handler
            .handle(get("reserved", recruiter()))
            .await
            .expect("read");

        assert!(
            visitor.is_none(),
            "the same as a case study that does not exist"
        );
        assert_eq!(
            sections(public),
            1,
            "the client's code is kept from visitors"
        );
        assert_eq!(sections(reserved), 2);
    }

    #[tokio::test]
    async fn an_unknown_slug_is_nothing() {
        let handler = PortfolioQueryHandler::new(with(&[]).await);

        assert!(
            handler
                .handle(get("nowhere", owner()))
                .await
                .expect("read")
                .is_none()
        );
    }
}
