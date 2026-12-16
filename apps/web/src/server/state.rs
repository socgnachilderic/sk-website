use std::sync::Arc;

use identity_application::commands::{
    CredentialsHandler, PasskeyEnrolmentHandler, RenewRecoveryCodesHandler, SessionHandler,
    SetPasswordHandler, SetUpHandler, SignInHandler,
};
use identity_application::queries::{
    AccessQueryHandler, GetAccessOverviewHandler, GetOwnerProfileHandler,
};
use identity_infrastructure::delivery::CodeDelivery;
use identity_infrastructure::identity_provider::ConfiguredProvider;
use identity_infrastructure::postgres::{PgAccessRepository, PgAccountRepository};
use identity_infrastructure::webauthn::{InvalidRelyingParty, WebauthnCeremony};
use resume_application::{GetAvailabilitiesHandler, StateAvailabilityHandler};
use resume_infrastructure::postgres::PgAvailabilityRepository;
use site_application::queries::GetJourneyQuotesHandler;
use site_infrastructure::postgres::PgQuoteRepository;
use sqlx::PgPool;

use super::SiteConfig;

type Accounts = PgAccountRepository;
type Access = PgAccessRepository;
type Provider = ConfiguredProvider;

/// Dependency container, cloned into every request: the use case handlers,
/// built once at start-up, and the site settings.
#[derive(Debug, Clone)]
pub struct AppState {
    pub(crate) get_owner_profile: Arc<GetOwnerProfileHandler<Accounts>>,
    pub(crate) get_journey_quotes: Arc<GetJourneyQuotesHandler<PgQuoteRepository>>,
    pub(crate) access: Arc<AccessQueryHandler<Accounts, Access>>,
    pub(crate) access_overview: Arc<GetAccessOverviewHandler<Access>>,
    pub(crate) enrolment: Arc<PasskeyEnrolmentHandler<Accounts, Access, WebauthnCeremony>>,
    pub(crate) sign_in: Arc<SignInHandler<Accounts, Access, WebauthnCeremony>>,
    pub(crate) sessions: Arc<SessionHandler<Access>>,
    pub(crate) credentials: Arc<CredentialsHandler<Accounts, Access, CodeDelivery, Provider>>,
    pub(crate) set_password: Arc<SetPasswordHandler<Access, Provider>>,
    pub(crate) set_up: Arc<SetUpHandler<Accounts, Access, Provider>>,
    pub(crate) renew_recovery_codes: Arc<RenewRecoveryCodesHandler<Access>>,
    pub(crate) get_availabilities: Arc<GetAvailabilitiesHandler<PgAvailabilityRepository>>,
    pub(crate) state_availability: Arc<StateAvailabilityHandler<PgAvailabilityRepository>>,
    site: SiteConfig,
}

impl AppState {
    /// # Errors
    ///
    /// [`InvalidRelyingParty`] when the site's origin cannot identify it to
    /// passkeys (an IP address).
    pub fn new(
        pool: PgPool,
        site: SiteConfig,
        delivery: CodeDelivery,
        provider: ConfiguredProvider,
    ) -> Result<Self, InvalidRelyingParty> {
        let accounts = Arc::new(PgAccountRepository::new(pool.clone()));
        let access = Arc::new(PgAccessRepository::new(pool.clone()));
        let quotes = Arc::new(PgQuoteRepository::new(pool.clone()));
        let availabilities = Arc::new(PgAvailabilityRepository::new(pool));
        let ceremony = Arc::new(WebauthnCeremony::new(site.origin(), "skc")?);
        let provider = Arc::new(provider);
        Ok(Self {
            get_owner_profile: Arc::new(GetOwnerProfileHandler::new(accounts.clone())),
            get_journey_quotes: Arc::new(GetJourneyQuotesHandler::new(quotes)),
            access: Arc::new(AccessQueryHandler::new(accounts.clone(), access.clone())),
            access_overview: Arc::new(GetAccessOverviewHandler::new(access.clone())),
            enrolment: Arc::new(PasskeyEnrolmentHandler::new(
                accounts.clone(),
                access.clone(),
                ceremony.clone(),
            )),
            sign_in: Arc::new(SignInHandler::new(
                accounts.clone(),
                access.clone(),
                ceremony,
            )),
            set_up: Arc::new(SetUpHandler::new(
                accounts.clone(),
                access.clone(),
                provider.clone(),
            )),
            credentials: Arc::new(CredentialsHandler::new(
                accounts,
                access.clone(),
                Arc::new(delivery),
                provider.clone(),
            )),
            set_password: Arc::new(SetPasswordHandler::new(access.clone(), provider)),
            sessions: Arc::new(SessionHandler::new(access.clone())),
            renew_recovery_codes: Arc::new(RenewRecoveryCodesHandler::new(access)),
            get_availabilities: Arc::new(GetAvailabilitiesHandler::new(availabilities.clone())),
            state_availability: Arc::new(StateAvailabilityHandler::new(availabilities)),
            site,
        })
    }

    pub fn site(&self) -> &SiteConfig {
        &self.site
    }
}
