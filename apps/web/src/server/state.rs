use std::sync::Arc;

use identity_application::queries::GetOwnerProfileHandler;
use identity_infrastructure::postgres::PgUserRepository;
use sqlx::PgPool;

use super::SiteConfig;

/// Dependency container, cloned into every request: the use case handlers,
/// built once at start-up, and the site settings.
#[derive(Debug, Clone)]
pub struct AppState {
    pub(crate) get_owner_profile: Arc<GetOwnerProfileHandler<PgUserRepository>>,
    site: SiteConfig,
}

impl AppState {
    pub fn new(pool: PgPool, site: SiteConfig) -> Self {
        let users = Arc::new(PgUserRepository::new(pool));
        Self {
            get_owner_profile: Arc::new(GetOwnerProfileHandler::new(users)),
            site,
        }
    }

    pub fn site(&self) -> &SiteConfig {
        &self.site
    }
}
