use std::sync::Arc;

use identity_application::queries::GetOwnerProfileHandler;
use identity_infrastructure::postgres::PgUserRepository;
use site_application::queries::GetJourneyQuotesHandler;
use site_infrastructure::postgres::PgQuoteRepository;
use sqlx::PgPool;

use super::SiteConfig;

/// Dependency container, cloned into every request: the use case handlers,
/// built once at start-up, and the site settings.
#[derive(Debug, Clone)]
pub struct AppState {
    pub(crate) get_owner_profile: Arc<GetOwnerProfileHandler<PgUserRepository>>,
    pub(crate) get_journey_quotes: Arc<GetJourneyQuotesHandler<PgQuoteRepository>>,
    site: SiteConfig,
}

impl AppState {
    pub fn new(pool: PgPool, site: SiteConfig) -> Self {
        let users = Arc::new(PgUserRepository::new(pool.clone()));
        let quotes = Arc::new(PgQuoteRepository::new(pool));
        Self {
            get_owner_profile: Arc::new(GetOwnerProfileHandler::new(users)),
            get_journey_quotes: Arc::new(GetJourneyQuotesHandler::new(quotes)),
            site,
        }
    }

    pub fn site(&self) -> &SiteConfig {
        &self.site
    }
}
