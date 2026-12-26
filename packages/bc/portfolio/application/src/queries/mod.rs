//! Reading case studies. Each reader sees those its visibility admits them
//! to (the public ones; the restricted ones too for a recruiter; drafts
//! too for the owner, marked as such, to review them before they go out),
//! and of each, only the sections meant for them.

mod editing;
mod get_case_study;
mod get_technology;
mod list_case_studies;

use std::sync::Arc;

use portfolio_domain::{CaseStudy, PortfolioRepository};
use sk_kernel::Actor;

pub use editing::{EditCaseStudy, OwnerCaseStudies, OwnerTechnologies};
pub use get_case_study::GetCaseStudy;
pub use get_technology::GetTechnology;
pub use list_case_studies::ListCaseStudies;

use crate::PortfolioError;

#[derive(Debug)]
pub struct PortfolioQueryHandler<R> {
    portfolio: Arc<R>,
}

impl<R> PortfolioQueryHandler<R> {
    pub fn new(portfolio: Arc<R>) -> Self {
        Self { portfolio }
    }
}

impl<R: PortfolioRepository> PortfolioQueryHandler<R> {
    /// The case studies `actor` may read, the latest started first.
    async fn visible(&self, actor: &Actor) -> Result<Vec<CaseStudy>, PortfolioError> {
        let mut case_studies: Vec<CaseStudy> = self
            .portfolio
            .case_studies()
            .await?
            .into_iter()
            .filter(|case_study| case_study.visibility().admits(actor))
            .collect();
        case_studies.sort_by_key(|case_study| std::cmp::Reverse(case_study.period().start()));
        Ok(case_studies)
    }
}
