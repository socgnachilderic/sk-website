use std::sync::Arc;

use audience_application::{CountPageViewHandler, GetTrafficHandler};
use audience_infrastructure::postgres::PgTrafficRepository;
use blog_application::commands::BlogCommandHandler;
use blog_application::queries::BlogQueryHandler;
use blog_infrastructure::postgres::PgBlogRepository;
use client_application::{
    BoardHandler, ClientCommandHandler, ClientQueryHandler, ConversationHandler, DocumentHandler,
    FeedbackHandler, NewsHandler, ProjectCommandHandler, ProjectQueryHandler,
};
use client_infrastructure::postgres::{
    PgActivityRepository, PgBoardRepository, PgClientRecords, PgContactRequestRepository,
    PgDocumentRepository, PgFeedbackRepository, PgFollowingRepository, PgMessageRepository,
    PgOrganisationRepository, PgProjectRepository,
};
use discussion_application::{DiscussionCommandHandler, DiscussionQueryHandler};
use discussion_infrastructure::postgres::{PgDiscussionRecords, PgDiscussionRepository};
use geography_application::queries::{
    ResolvePlaceHandler, SearchCitiesHandler, SearchCountriesHandler,
};
use geography_infrastructure::KeshvarCountries;
use geography_infrastructure::postgres::PgCityRepository;
use identity_application::commands::{
    CredentialsHandler, PasskeyEnrolmentHandler, RenewRecoveryCodesHandler, SessionHandler,
    SetPasswordHandler, SetUpHandler, SignInHandler, Throttled,
};
use identity_application::directory::{
    DirectoryCommandHandler, DirectoryQueryHandler, DirectoryRecords,
};
use identity_application::invitations::{InvitationCommandHandler, InvitationQueryHandler};
use identity_application::members::{AccountHandler, MembershipHandler};
use identity_application::queries::{
    AccessQueryHandler, GetAccessOverviewHandler, GetOwnerProfileHandler,
};
use identity_infrastructure::delivery::{CodeDelivery, LinkDelivery};
use identity_infrastructure::identity_provider::ConfiguredProvider;
use identity_infrastructure::postgres::{
    PgAccessRepository, PgAccountRecords, PgAccountRepository, PgInvitationRepository,
    PgSignUpRepository, PgThrottleRepository,
};
use identity_infrastructure::webauthn::{InvalidRelyingParty, WebauthnCeremony};
use portfolio_application::Agreed;
use portfolio_application::commands::PortfolioCommandHandler;
use portfolio_application::queries::PortfolioQueryHandler;

use super::read_cache::{Cached, ReadCache};
use portfolio_infrastructure::postgres::PgPortfolioRepository;
use resume_application::catalogue::{
    CatalogueCommandHandler, GetCatalogueHandler, GetProfileHandler, GetResumeHandler,
};
use resume_application::presentation::{PresentationCommandHandler, PresentationQueryHandler};
use resume_application::sent::{
    FreezePresentationHandler, PreviewPresentationHandler, ReadSentPresentationHandler,
    RecordReadingHandler,
};
use resume_application::{GetAvailabilitiesHandler, StateAvailabilityHandler};
use resume_infrastructure::postgres::{
    PgAvailabilityRepository, PgCatalogueRepository, PgPresentationRepository, PgReadingRecords,
    PgSnapshotRepository,
};
use site_application::commands::{LibraryCommandHandler, PageCommandHandler, PostCommandHandler};
use site_application::queries::{
    GetFooterQuoteHandler, GetJourneyQuotesHandler, GetNotablePostsHandler,
    GetReadingNotebookHandler, LibraryQueryHandler, PageQueryHandler,
};
use site_infrastructure::postgres::{
    PgNotablePostRepository, PgPageRepository, PgQuoteRepository, PgReadingRepository,
};
use sk_audit::{JournalHandler, PgAuditTrail, PgJournalRecords};
use sk_kernel::Recorded;
use sk_media::s3::S3Store;
use sk_search::PgSearchIndex;
use sqlx::PgPool;

use super::agreements::SiteAgreements;
use super::client_files::ClientFiles;
use super::clients::SiteClients;
use super::discussions::SiteDiscussions;
use super::figures::SiteFigures;
use super::flood_guard::FloodGuard;
use super::media::Media;
use super::projects::PortfolioProjects;
use super::readers::InvitedReaders;
use super::{Deliveries, SiteConfig};

type Accounts = PgAccountRepository;
type Access = PgAccessRepository;
type Provider = ConfiguredProvider;
type Credentials = CredentialsHandler<Accounts, Access, CodeDelivery, Provider>;
type Throttle = PgThrottleRepository;
type Presentations = PgPresentationRepository;
type Catalogue = PgCatalogueRepository;
type Invitations = PgInvitationRepository;
type Snapshots = PgSnapshotRepository;

/// The owner's changes to their résumé, each told to the journal.
pub(crate) type CatalogueWriter =
    Recorded<CatalogueCommandHandler<Catalogue, Presentations>, PgAuditTrail>;

/// What is done about clients, each change told to the journal.
pub(crate) type ClientWriter = Recorded<
    ClientCommandHandler<
        PgContactRequestRepository,
        PgOrganisationRepository,
        SiteClients,
        SiteClients,
    >,
    PgAuditTrail,
>;

/// What is done on the clients' projects, each change told to the journal.
pub(crate) type ProjectWriter = Recorded<
    ProjectCommandHandler<PgProjectRepository, PgOrganisationRepository, PgActivityRepository>,
    PgAuditTrail,
>;

/// The threads of the projects, and who follows them.
pub(crate) type Conversations = ConversationHandler<
    PgMessageRepository,
    PgFollowingRepository,
    PgProjectRepository,
    PgOrganisationRepository,
>;

/// Becoming a member.
pub(crate) type Membership =
    MembershipHandler<Accounts, Access, PgSignUpRepository, Provider, LinkDelivery>;

/// Everything the site keeps about a person, each context its share. The
/// account goes last: the others are found by it.
pub(crate) type SiteRecords = (
    (PgClientRecords, (PgReadingRecords, PgDiscussionRecords)),
    (
        (PgJournalRecords, DirectoryRecords<PgSearchIndex>),
        PgAccountRecords,
    ),
);

/// What anyone does with their own account.
pub(crate) type AccountDesk = AccountHandler<Accounts, Access, SiteRecords>;

/// The documents of the projects, and their files.
pub(crate) type Documents = DocumentHandler<
    PgDocumentRepository,
    ClientFiles,
    PgProjectRepository,
    PgOrganisationRepository,
>;

/// What tells the people of a project what happened on it.
pub(crate) type Newsroom = NewsHandler<
    PgActivityRepository,
    PgFollowingRepository,
    PgProjectRepository,
    PgOrganisationRepository,
    SiteClients,
    SiteClients,
>;

/// What readers write, then what the owner decides about it.
pub(crate) type DiscussionWriter =
    DiscussionCommandHandler<PgDiscussionRepository, SiteDiscussions>;

/// The owner's boards of tasks, one per project.
pub(crate) type Boards =
    BoardHandler<PgBoardRepository, PgProjectRepository, PgOrganisationRepository>;

/// What clients say of the collaboration, and agree to show of it.
pub(crate) type Feedbacks =
    FeedbackHandler<PgFeedbackRepository, PgProjectRepository, PgOrganisationRepository>;

/// The case studies as their clients let them be read, answered from memory
/// when they can be.
pub(crate) type Portfolio =
    Cached<PortfolioQueryHandler<Agreed<PgPortfolioRepository, SiteAgreements>>>;
type PortfolioWriter =
    Recorded<PortfolioCommandHandler<PgPortfolioRepository, SiteAgreements>, PgAuditTrail>;
pub(crate) type Blog = Cached<BlogQueryHandler<PgBlogRepository>>;

/// `handler`, answering from `cache` what it already read.
fn cached<H>(handler: H, cache: &ReadCache) -> Arc<Cached<H>> {
    Arc::new(Cached::new(Arc::new(handler), cache.clone()))
}

/// Dependency container, cloned into every request: the use case handlers,
/// built once at start-up, and the site settings.
#[derive(Debug, Clone)]
pub struct AppState {
    pub(crate) get_owner_profile: Arc<Cached<GetOwnerProfileHandler<Accounts>>>,
    pub(crate) get_journey_quotes: Arc<Cached<GetJourneyQuotesHandler<PgQuoteRepository>>>,
    pub(crate) get_reading_notebook: Arc<Cached<GetReadingNotebookHandler<PgReadingRepository>>>,
    pub(crate) get_footer_quote: Arc<GetFooterQuoteHandler<PgReadingRepository>>,
    pub(crate) get_notable_posts: Arc<Cached<GetNotablePostsHandler<PgNotablePostRepository>>>,
    /// The owner's reads of the quotes, books and publications, whole.
    pub(crate) library:
        Arc<LibraryQueryHandler<PgQuoteRepository, PgReadingRepository, PgNotablePostRepository>>,
    pub(crate) librarian:
        Arc<Recorded<LibraryCommandHandler<PgQuoteRepository, PgReadingRepository>, PgAuditTrail>>,
    pub(crate) post_writer:
        Arc<Recorded<PostCommandHandler<PgNotablePostRepository>, PgAuditTrail>>,
    /// The site's own pages: the lines the owner rewrote, the pages they tell.
    pub(crate) pages: Arc<Cached<PageQueryHandler<PgPageRepository>>>,
    /// The owner's reads of the pages, unpublished ones included.
    pub(crate) pages_desk: Arc<PageQueryHandler<PgPageRepository>>,
    pub(crate) page_writer: Arc<Recorded<PageCommandHandler<PgPageRepository>, PgAuditTrail>>,
    pub(crate) access: Arc<AccessQueryHandler<Accounts, Access>>,
    pub(crate) access_overview: Arc<GetAccessOverviewHandler<Access>>,
    pub(crate) enrolment: Arc<PasskeyEnrolmentHandler<Accounts, Access, WebauthnCeremony>>,
    pub(crate) sign_in: Arc<SignInHandler<Accounts, Access, WebauthnCeremony>>,
    pub(crate) sessions: Arc<SessionHandler<Access>>,
    /// Signing in with a recovery code, slowed down for whoever keeps failing.
    pub(crate) recovery: Arc<Throttled<SessionHandler<Access>, Throttle>>,
    /// Signing in with a password or a one-time code, slowed down for
    /// whoever keeps failing.
    pub(crate) credentials: Arc<Throttled<Credentials, Throttle>>,
    /// Sending one-time codes.
    pub(crate) sign_in_codes: Arc<Credentials>,
    pub(crate) set_password: Arc<SetPasswordHandler<Access, Provider>>,
    pub(crate) set_up: Arc<SetUpHandler<Accounts, Access, Provider>>,
    pub(crate) renew_recovery_codes: Arc<RenewRecoveryCodesHandler<Access>>,
    pub(crate) get_availabilities: Arc<GetAvailabilitiesHandler<PgAvailabilityRepository>>,
    pub(crate) state_availability: Arc<StateAvailabilityHandler<PgAvailabilityRepository>>,
    pub(crate) get_profile: Arc<Cached<GetProfileHandler<PgCatalogueRepository>>>,
    pub(crate) get_resume: Arc<Cached<GetResumeHandler<PgCatalogueRepository>>>,
    /// The owner's reads of their profile and catalogue, whole.
    pub(crate) get_catalogue: Arc<GetCatalogueHandler<Catalogue>>,
    pub(crate) catalogue_writer: Arc<CatalogueWriter>,
    pub(crate) search_countries: Arc<SearchCountriesHandler<KeshvarCountries>>,
    pub(crate) search_cities: Arc<SearchCitiesHandler<PgCityRepository>>,
    pub(crate) resolve_place: Arc<ResolvePlaceHandler<KeshvarCountries, PgCityRepository>>,
    pub(crate) portfolio: Arc<Portfolio>,
    /// The owner's reads of the case studies, every section and every word:
    /// never cached.
    pub(crate) portfolio_desk: Arc<PortfolioQueryHandler<PgPortfolioRepository>>,
    pub(crate) portfolio_writer: Arc<PortfolioWriter>,
    pub(crate) blog: Arc<Blog>,
    /// The owner's reads of the articles, drafts included: never cached.
    pub(crate) blog_desk: Arc<BlogQueryHandler<PgBlogRepository>>,
    pub(crate) blog_writer: Arc<Recorded<BlogCommandHandler<PgBlogRepository>, PgAuditTrail>>,
    /// The journal of the owner's changes, which the writers above fill.
    pub(crate) journal: Arc<JournalHandler<PgAuditTrail>>,
    pub(crate) presentations:
        Arc<PresentationQueryHandler<Presentations, Catalogue, PortfolioProjects>>,
    pub(crate) compose_presentation: Arc<
        Recorded<
            PresentationCommandHandler<Presentations, Catalogue, PortfolioProjects>,
            PgAuditTrail,
        >,
    >,
    pub(crate) freeze_presentation:
        Arc<FreezePresentationHandler<Presentations, Catalogue, PortfolioProjects, Snapshots>>,
    pub(crate) preview_presentation: Arc<PreviewPresentationHandler<Catalogue, PortfolioProjects>>,
    pub(crate) read_sent_presentation: Arc<ReadSentPresentationHandler<Snapshots, InvitedReaders>>,
    pub(crate) record_reading: Arc<RecordReadingHandler<Snapshots, InvitedReaders>>,
    /// What a download of a sent presentation is checked and recorded with;
    /// its typesetter is made per request, in the owner's name.
    pub(crate) snapshots: Arc<Snapshots>,
    pub(crate) readers: Arc<InvitedReaders>,
    pub(crate) count_page_view: Arc<CountPageViewHandler<PgTrafficRepository>>,
    pub(crate) get_traffic: Arc<GetTrafficHandler<PgTrafficRepository>>,
    pub(crate) invitations: Arc<InvitationQueryHandler<Accounts, Access, Invitations>>,
    pub(crate) invite: Arc<InvitationCommandHandler<Accounts, Access, Invitations, LinkDelivery>>,
    pub(crate) clients:
        Arc<ClientQueryHandler<PgContactRequestRepository, PgOrganisationRepository>>,
    pub(crate) client_writer: Arc<ClientWriter>,
    pub(crate) projects: Arc<
        ProjectQueryHandler<PgProjectRepository, PgOrganisationRepository, PgActivityRepository>,
    >,
    pub(crate) project_writer: Arc<ProjectWriter>,
    pub(crate) boards: Arc<Boards>,
    pub(crate) conversations: Arc<Conversations>,
    pub(crate) message_writer: Arc<Recorded<Conversations, PgAuditTrail>>,
    pub(crate) news: Arc<Newsroom>,
    pub(crate) documents: Arc<Documents>,
    pub(crate) document_writer: Arc<Recorded<Documents, PgAuditTrail>>,
    pub(crate) feedback: Arc<Feedbacks>,
    pub(crate) feedback_writer: Arc<Recorded<Feedbacks, PgAuditTrail>>,
    /// What clients agreed to publish, for everyone.
    pub(crate) testimonials: Arc<Cached<Feedbacks>>,
    pub(crate) board_writer: Arc<Recorded<Boards, PgAuditTrail>>,
    pub(crate) discussions: Arc<DiscussionQueryHandler<PgDiscussionRepository, SiteDiscussions>>,
    pub(crate) discussion_writer: Arc<Recorded<DiscussionWriter, PgAuditTrail>>,
    /// Counts the comments visitors report.
    pub(crate) report_guard: FloodGuard,
    pub(crate) contact_guard: FloodGuard,
    /// Counts the links new members ask for.
    pub(crate) join_guard: FloodGuard,
    /// Passwords and codes, and the accounts held elsewhere.
    pub(crate) provider: Arc<Provider>,
    pub(crate) membership: Arc<Membership>,
    pub(crate) account: Arc<AccountDesk>,
    /// The recruiters and companies the invitation form suggests.
    pub(crate) directory: Arc<DirectoryQueryHandler<Accounts, Invitations, PgSearchIndex>>,
    pub(crate) file_recruiter: Arc<DirectoryCommandHandler<Accounts, Invitations, PgSearchIndex>>,
    /// The documents' images, when a media store is set.
    pub(crate) media: Option<Arc<Media>>,
    /// What the public pages read again and again, kept between requests.
    pub(crate) cache: ReadCache,
    site: SiteConfig,
}

impl AppState {
    /// # Errors
    ///
    /// [`InvalidRelyingParty`] when the site's origin cannot identify it to
    /// passkeys (an IP address).
    #[allow(
        clippy::too_many_lines,
        reason = "the composition root wires every use case in one place"
    )]
    pub fn new(
        pool: PgPool,
        site: SiteConfig,
        deliveries: Deliveries,
        provider: ConfiguredProvider,
        media: Option<S3Store>,
    ) -> Result<Self, InvalidRelyingParty> {
        let Deliveries { codes, links } = deliveries;
        let accounts = Arc::new(PgAccountRepository::new(pool.clone()));
        let access = Arc::new(PgAccessRepository::new(pool.clone()));
        let throttle = Arc::new(PgThrottleRepository::new(pool.clone()));
        let quotes = Arc::new(PgQuoteRepository::new(pool.clone()));
        let reading = Arc::new(PgReadingRepository::new(pool.clone()));
        let posts = Arc::new(PgNotablePostRepository::new(pool.clone()));
        let availabilities = Arc::new(PgAvailabilityRepository::new(pool.clone()));
        let cities = Arc::new(PgCityRepository::new(pool.clone()));
        let catalogue = Arc::new(PgCatalogueRepository::new(pool.clone()));
        let presentations = Arc::new(PgPresentationRepository::new(pool.clone()));
        let snapshots = Arc::new(PgSnapshotRepository::new(pool.clone()));
        let invitations = Arc::new(PgInvitationRepository::new(pool.clone()));
        let traffic = Arc::new(PgTrafficRepository::new(pool.clone()));
        let search = Arc::new(PgSearchIndex::new(pool.clone()));
        let invitation_queries = Arc::new(InvitationQueryHandler::new(
            accounts.clone(),
            access.clone(),
            invitations.clone(),
        ));
        let cache = ReadCache::default();
        let articles = Arc::new(PgBlogRepository::new(pool.clone()));
        let blog = cached(BlogQueryHandler::new(articles.clone()), &cache);
        let blog_desk = Arc::new(BlogQueryHandler::new(articles.clone()));
        let trail = Arc::new(PgAuditTrail::new(pool.clone()));
        let figures = Arc::new(SiteFigures);
        let blog_writer = Arc::new(Recorded::new(
            BlogCommandHandler::new(articles, figures.clone()),
            trail.clone(),
        ));
        let site_pages = Arc::new(PgPageRepository::new(pool.clone()));
        let pages_desk = Arc::new(PageQueryHandler::new(site_pages.clone()));
        let requests = Arc::new(PgContactRequestRepository::new(pool.clone()));
        let organisations = Arc::new(PgOrganisationRepository::new(pool.clone()));
        let client_projects = Arc::new(PgProjectRepository::new(pool.clone()));
        let boards = Arc::new(PgBoardRepository::new(pool.clone()));
        let messages = Arc::new(PgMessageRepository::new(pool.clone()));
        let activity = Arc::new(PgActivityRepository::new(pool.clone()));
        let documents = Arc::new(PgDocumentRepository::new(pool.clone()));
        let files = Arc::new(ClientFiles(media.clone()));
        let following = Arc::new(PgFollowingRepository::new(pool.clone()));
        let case_studies = Arc::new(PgPortfolioRepository::new(pool.clone()));
        let said = Arc::new(PgFeedbackRepository::new(pool.clone()));
        let feedback = Arc::new(FeedbackHandler::new(
            said.clone(),
            client_projects.clone(),
            organisations.clone(),
        ));
        let agreements = Arc::new(SiteAgreements(feedback.clone()));
        let portfolio_desk = Arc::new(PortfolioQueryHandler::new(case_studies.clone()));
        let portfolio_writer = Arc::new(Recorded::new(
            PortfolioCommandHandler::new(case_studies.clone(), figures.clone(), agreements.clone()),
            trail.clone(),
        ));
        let portfolio = cached(
            PortfolioQueryHandler::new(Arc::new(Agreed::new(case_studies, agreements))),
            &cache,
        );
        let projects = Arc::new(PortfolioProjects::new(portfolio.clone()));
        let readers = Arc::new(InvitedReaders::new(invitation_queries.clone()));
        let countries = Arc::new(KeshvarCountries);
        let ceremony = Arc::new(WebauthnCeremony::new(site.origin(), "skc")?);
        let provider = Arc::new(provider);
        let credentials = Arc::new(CredentialsHandler::new(
            accounts.clone(),
            access.clone(),
            Arc::new(codes),
            provider.clone(),
        ));
        let links = Arc::new(links);
        let invite = Arc::new(InvitationCommandHandler::new(
            accounts.clone(),
            access.clone(),
            invitations.clone(),
            links.clone(),
        ));
        let site_clients = Arc::new(SiteClients::new(
            invite.clone(),
            accounts.clone(),
            links.clone(),
        ));
        let discussions = Arc::new(PgDiscussionRepository::new(pool.clone()));
        let site_discussions = Arc::new(SiteDiscussions::new(
            accounts.clone(),
            blog_desk.clone(),
            feedback.clone(),
            links.clone(),
        ));
        let sessions = Arc::new(SessionHandler::new(access.clone()));
        Ok(Self {
            get_owner_profile: cached(GetOwnerProfileHandler::new(accounts.clone()), &cache),
            library: Arc::new(LibraryQueryHandler::new(
                quotes.clone(),
                reading.clone(),
                posts.clone(),
            )),
            librarian: Arc::new(Recorded::new(
                LibraryCommandHandler::new(quotes.clone(), reading.clone()),
                trail.clone(),
            )),
            post_writer: Arc::new(Recorded::new(
                PostCommandHandler::new(posts.clone()),
                trail.clone(),
            )),
            pages: Arc::new(Cached::new(pages_desk.clone(), cache.clone())),
            pages_desk,
            page_writer: Arc::new(Recorded::new(
                PageCommandHandler::new(site_pages, figures),
                trail.clone(),
            )),
            get_journey_quotes: cached(GetJourneyQuotesHandler::new(quotes), &cache),
            get_reading_notebook: cached(GetReadingNotebookHandler::new(reading.clone()), &cache),
            get_footer_quote: Arc::new(GetFooterQuoteHandler::new(reading)),
            get_notable_posts: cached(GetNotablePostsHandler::new(posts), &cache),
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
            credentials: Arc::new(Throttled::new(credentials.clone(), throttle.clone())),
            sign_in_codes: credentials,
            set_password: Arc::new(SetPasswordHandler::new(access.clone(), provider.clone())),
            recovery: Arc::new(Throttled::new(sessions.clone(), throttle)),
            sessions,
            renew_recovery_codes: Arc::new(RenewRecoveryCodesHandler::new(access.clone())),
            get_availabilities: Arc::new(GetAvailabilitiesHandler::new(availabilities.clone())),
            state_availability: Arc::new(StateAvailabilityHandler::new(availabilities)),
            get_profile: cached(GetProfileHandler::new(catalogue.clone()), &cache),
            get_resume: cached(GetResumeHandler::new(catalogue.clone()), &cache),
            get_catalogue: Arc::new(GetCatalogueHandler::new(catalogue.clone())),
            catalogue_writer: Arc::new(Recorded::new(
                CatalogueCommandHandler::new(catalogue.clone(), presentations.clone()),
                trail.clone(),
            )),
            presentations: Arc::new(PresentationQueryHandler::new(
                presentations.clone(),
                catalogue.clone(),
                projects.clone(),
            )),
            compose_presentation: Arc::new(Recorded::new(
                PresentationCommandHandler::new(
                    presentations.clone(),
                    catalogue.clone(),
                    projects.clone(),
                ),
                trail.clone(),
            )),
            preview_presentation: Arc::new(PreviewPresentationHandler::new(
                catalogue.clone(),
                projects.clone(),
            )),
            freeze_presentation: Arc::new(FreezePresentationHandler::new(
                presentations,
                catalogue,
                projects,
                snapshots.clone(),
            )),
            read_sent_presentation: Arc::new(ReadSentPresentationHandler::new(
                snapshots.clone(),
                readers.clone(),
            )),
            record_reading: Arc::new(RecordReadingHandler::new(
                snapshots.clone(),
                readers.clone(),
            )),
            snapshots,
            readers,
            count_page_view: Arc::new(CountPageViewHandler::new(traffic.clone())),
            get_traffic: Arc::new(GetTrafficHandler::new(traffic)),
            invite,
            conversations: Arc::new(ConversationHandler::new(
                messages.clone(),
                following.clone(),
                client_projects.clone(),
                organisations.clone(),
            )),
            message_writer: Arc::new(Recorded::new(
                ConversationHandler::new(
                    messages,
                    following.clone(),
                    client_projects.clone(),
                    organisations.clone(),
                ),
                trail.clone(),
            )),
            documents: Arc::new(DocumentHandler::new(
                documents.clone(),
                files.clone(),
                client_projects.clone(),
                organisations.clone(),
            )),
            document_writer: Arc::new(Recorded::new(
                DocumentHandler::new(
                    documents,
                    files,
                    client_projects.clone(),
                    organisations.clone(),
                ),
                trail.clone(),
            )),
            news: Arc::new(NewsHandler::new(
                activity.clone(),
                following,
                client_projects.clone(),
                organisations.clone(),
                site_clients.clone(),
                site_clients.clone(),
            )),
            testimonials: Arc::new(Cached::new(feedback.clone(), cache.clone())),
            feedback,
            feedback_writer: Arc::new(Recorded::new(
                FeedbackHandler::new(said, client_projects.clone(), organisations.clone()),
                trail.clone(),
            )),
            boards: Arc::new(BoardHandler::new(
                boards.clone(),
                client_projects.clone(),
                organisations.clone(),
            )),
            board_writer: Arc::new(Recorded::new(
                BoardHandler::new(boards, client_projects.clone(), organisations.clone()),
                trail.clone(),
            )),
            projects: Arc::new(ProjectQueryHandler::new(
                client_projects.clone(),
                organisations.clone(),
                activity.clone(),
            )),
            project_writer: Arc::new(Recorded::new(
                ProjectCommandHandler::new(client_projects, organisations.clone(), activity),
                trail.clone(),
            )),
            clients: Arc::new(ClientQueryHandler::new(
                requests.clone(),
                organisations.clone(),
            )),
            client_writer: Arc::new(Recorded::new(
                ClientCommandHandler::new(
                    requests,
                    organisations,
                    site_clients.clone(),
                    site_clients,
                ),
                trail.clone(),
            )),
            discussions: Arc::new(DiscussionQueryHandler::new(
                discussions.clone(),
                site_discussions.clone(),
            )),
            discussion_writer: Arc::new(Recorded::new(
                DiscussionCommandHandler::new(discussions, site_discussions),
                trail.clone(),
            )),
            report_guard: FloodGuard::default(),
            contact_guard: FloodGuard::default(),
            join_guard: FloodGuard::default(),
            membership: Arc::new(MembershipHandler::new(
                accounts.clone(),
                access.clone(),
                Arc::new(PgSignUpRepository::new(pool.clone())),
                provider.clone(),
                links.clone(),
            )),
            provider: provider.clone(),
            account: Arc::new(AccountHandler::new(
                accounts.clone(),
                access.clone(),
                Arc::new((
                    (
                        PgClientRecords::new(pool.clone()),
                        (
                            PgReadingRecords::new(pool.clone()),
                            PgDiscussionRecords::new(pool.clone()),
                        ),
                    ),
                    (
                        (
                            PgJournalRecords::new(pool.clone()),
                            DirectoryRecords::new(search.clone()),
                        ),
                        PgAccountRecords::new(pool),
                    ),
                )),
            )),
            directory: Arc::new(DirectoryQueryHandler::new(
                accounts.clone(),
                invitations.clone(),
                search.clone(),
            )),
            file_recruiter: Arc::new(DirectoryCommandHandler::new(
                accounts.clone(),
                invitations,
                search,
            )),
            invitations: invitation_queries,
            search_countries: Arc::new(SearchCountriesHandler::new(countries.clone())),
            search_cities: Arc::new(SearchCitiesHandler::new(cities.clone())),
            resolve_place: Arc::new(ResolvePlaceHandler::new(countries, cities)),
            portfolio,
            portfolio_desk,
            portfolio_writer,
            blog,
            blog_desk,
            blog_writer,
            journal: Arc::new(JournalHandler::new(trail)),
            media: media.map(|store| Arc::new(Media::new(store))),
            cache,
            site,
        })
    }

    /// The memory of what the public pages read, for the listener that
    /// empties it.
    pub fn cache(&self) -> ReadCache {
        self.cache.clone()
    }

    /// Deletes for good what has waited long enough in the trash; a failure
    /// is logged, and the next round tries again.
    pub(crate) async fn purge_trash(&self) {
        use blog_application::commands::PurgeTrash;
        use client_application::EraseOldRequests;
        use discussion_application::TidyDiscussions;
        use identity_application::members::EraseOldSignUps;
        use resume_application::presentation::PurgePresentationTrash;
        use sk_kernel::CommandHandler;

        let now = chrono::Utc::now();

        match self.blog_writer.handle(PurgeTrash { now }).await {
            Ok(titles) if !titles.is_empty() => {
                tracing::info!(count = titles.len(), "articles deleted from the trash");
            }
            Ok(_) => {}
            Err(error) => tracing::error!(%error, "cannot empty the trash of articles"),
        }

        match self
            .compose_presentation
            .handle(PurgePresentationTrash { now })
            .await
        {
            Ok(titles) if !titles.is_empty() => {
                tracing::info!(count = titles.len(), "presentations deleted from the trash");
            }
            Ok(_) => {}
            Err(error) => tracing::error!(%error, "cannot empty the trash of presentations"),
        }

        match self
            .client_writer
            .inner()
            .handle(EraseOldRequests { now })
            .await
        {
            Ok(0) => {}
            Ok(count) => tracing::info!(count, "old contact requests erased"),
            Err(error) => tracing::error!(%error, "cannot erase the old contact requests"),
        }

        if let Err(error) = self
            .discussion_writer
            .inner()
            .handle(TidyDiscussions { now })
            .await
        {
            tracing::error!(%error, "cannot erase the discussions nobody needs");
        }

        if let Err(error) = self.membership.handle(EraseOldSignUps { now }).await {
            tracing::error!(%error, "cannot erase the sign-ups nobody finished");
        }
    }

    pub fn site(&self) -> &SiteConfig {
        &self.site
    }
}
