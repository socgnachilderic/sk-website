//! Server-only wiring: builds the use case handlers once at start-up and
//! shares them with the server functions through the Leptos context.

use std::sync::Arc;

use identity_application::queries::GetOwnerProfileHandler;
use identity_infrastructure::postgres::PgUserRepository;
use sqlx::PgPool;

/// Dependency container, cloned into every request.
#[derive(Debug, Clone)]
pub struct AppState {
    pub(crate) get_owner_profile: Arc<GetOwnerProfileHandler<PgUserRepository>>,
}

impl AppState {
    pub fn new(pool: PgPool) -> Self {
        let users = Arc::new(PgUserRepository::new(pool));
        Self {
            get_owner_profile: Arc::new(GetOwnerProfileHandler::new(users)),
        }
    }
}
