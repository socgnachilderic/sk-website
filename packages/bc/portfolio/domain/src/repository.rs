use std::future::Future;

use sk_kernel::RepositoryError;

use crate::{CaseStudy, Slug, Technology};

/// Persistence port for case studies and the technologies they use.
pub trait PortfolioRepository: Send + Sync {
    /// Inserts the technology, or renames the one with the same slug.
    fn save_technology(
        &self,
        technology: &Technology,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// Every technology, by name.
    fn technologies(&self)
    -> impl Future<Output = Result<Vec<Technology>, RepositoryError>> + Send;

    /// Inserts the case study, or replaces the one with the same slug. Every
    /// technology it uses must be saved.
    fn save_case_study(
        &self,
        case_study: &CaseStudy,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn find_case_study(
        &self,
        slug: &Slug,
    ) -> impl Future<Output = Result<Option<CaseStudy>, RepositoryError>> + Send;

    /// Every case study, drafts included, the latest started first.
    fn case_studies(&self) -> impl Future<Output = Result<Vec<CaseStudy>, RepositoryError>> + Send;
}
