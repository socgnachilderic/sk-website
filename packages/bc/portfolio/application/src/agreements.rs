//! What a client lets the site tell of their project. A case study drawn
//! from it is read by others only while they agree, without the words they
//! keep private.

use std::future::Future;
use std::sync::Arc;

use portfolio_domain::{CaseStudy, PortfolioRepository, Slug, Technology};
use sk_document::Mask;
use sk_kernel::{RepositoryError, Visibility};
use uuid::Uuid;

/// The clients' agreements, held by another context.
pub trait ClientAgreements: Send + Sync {
    /// The words `project`'s case study keeps out, or `None` while its
    /// client does not agree to there being one.
    fn kept_private(
        &self,
        project: Uuid,
    ) -> impl Future<Output = Result<Option<Vec<String>>, RepositoryError>> + Send;
}

/// The portfolio as the clients let it be read: the repository readers are
/// answered from. Nothing it gives should be saved back: the words a client
/// keeps private are missing from it.
#[derive(Debug)]
pub struct Agreed<R, A> {
    portfolio: Arc<R>,
    agreements: Arc<A>,
}

impl<R, A> Agreed<R, A> {
    pub fn new(portfolio: Arc<R>, agreements: Arc<A>) -> Self {
        Self {
            portfolio,
            agreements,
        }
    }
}

impl<R: PortfolioRepository, A: ClientAgreements> Agreed<R, A> {
    async fn agreed(&self, case_study: CaseStudy) -> Result<CaseStudy, RepositoryError> {
        let Some(project) = case_study.client_project() else {
            return Ok(case_study);
        };

        Ok(match self.agreements.kept_private(project).await? {
            Some(words) => case_study.without(&Mask::new(words.iter().map(String::as_str))),
            None => case_study.shown_to(Visibility::Private),
        })
    }
}

impl<R: PortfolioRepository, A: ClientAgreements> PortfolioRepository for Agreed<R, A> {
    async fn save_technology(&self, technology: &Technology) -> Result<(), RepositoryError> {
        self.portfolio.save_technology(technology).await
    }

    async fn technologies(&self) -> Result<Vec<Technology>, RepositoryError> {
        self.portfolio.technologies().await
    }

    async fn save_case_study(&self, case_study: &CaseStudy) -> Result<(), RepositoryError> {
        self.portfolio.save_case_study(case_study).await
    }

    async fn find_case_study(&self, slug: &Slug) -> Result<Option<CaseStudy>, RepositoryError> {
        match self.portfolio.find_case_study(slug).await? {
            Some(case_study) => self.agreed(case_study).await.map(Some),
            None => Ok(None),
        }
    }

    async fn case_studies(&self) -> Result<Vec<CaseStudy>, RepositoryError> {
        let mut agreed = Vec::new();

        for case_study in self.portfolio.case_studies().await? {
            agreed.push(self.agreed(case_study).await?);
        }

        Ok(agreed)
    }
}

#[cfg(test)]
mod tests {
    use sk_kernel::{Actor, Language, QueryHandler};

    use super::*;
    use crate::queries::{GetCaseStudy, PortfolioQueryHandler};
    use crate::testing::{Agreements, case_study, owner, with};

    async fn read(agreements: Agreements, actor: Actor) -> Option<crate::CaseStudyDto> {
        let portfolio = with(&[("other", &["rust", "leptos", "sql"], Visibility::Public)]).await;
        let told = case_study("stock", &["rust", "leptos", "sql"], Visibility::Public)
            .drawn_from(Uuid::nil());
        portfolio.save_case_study(&told).await.expect("saved");
        PortfolioQueryHandler::new(Arc::new(Agreed::new(portfolio, Arc::new(agreements))))
            .handle(GetCaseStudy {
                actor,
                language: Language::English,
                slug: "stock".parse().expect("a slug"),
            })
            .await
            .expect("read")
    }

    #[tokio::test]
    async fn without_the_client_s_agreement_only_the_owner_reads_it() {
        assert!(read(Agreements(None), Actor::Visitor).await.is_none());

        let owner = read(Agreements(None), owner()).await.expect("read");
        assert_eq!(owner.summary.visibility, Visibility::Private);
    }

    #[tokio::test]
    async fn the_words_the_client_keeps_private_reach_nobody() {
        let kept = || Agreements(Some(vec!["tagline".to_owned(), "Context".to_owned()]));

        for reader in [Actor::Visitor, owner()] {
            let told = read(kept(), reader).await.expect("read");
            assert_eq!(told.summary.tagline, "A •••");
            let body = serde_json::to_string(&told.body).expect("serialised");
            assert!(!body.contains("Context"), "{body}");
        }
    }
}
