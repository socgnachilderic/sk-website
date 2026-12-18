use std::sync::Arc;

use resume_domain::CatalogueRepository;
use sk_kernel::QueryHandler;

use super::ProfileTextDto;
use crate::ResumeError;

/// Reads the owner's profile in every language: the job title shown beside
/// their name on each page.
#[derive(Debug, Clone, Copy, Default)]
pub struct GetProfile;

#[derive(Debug)]
pub struct GetProfileHandler<R> {
    catalogue: Arc<R>,
}

impl<R> GetProfileHandler<R> {
    pub fn new(catalogue: Arc<R>) -> Self {
        Self { catalogue }
    }
}

impl<R: CatalogueRepository> QueryHandler<GetProfile> for GetProfileHandler<R> {
    /// One text per language; empty until a profile is imported.
    type Output = Vec<ProfileTextDto>;
    type Error = ResumeError;

    async fn handle(&self, _query: GetProfile) -> Result<Vec<ProfileTextDto>, ResumeError> {
        let profile = self.catalogue.profile().await?;
        Ok(profile
            .iter()
            .flat_map(resume_domain::OwnerProfile::texts)
            .map(|(language, text)| ProfileTextDto::new(*language, text))
            .collect())
    }
}
