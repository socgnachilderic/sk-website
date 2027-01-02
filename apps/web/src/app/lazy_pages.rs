//! Pages whose code the browser downloads only when it opens them: the
//! sign-in, the account, the administration and the recruiter's
//! presentation, and the public pages read less often (articles, workshops, method,
//! reading notebook, contact, legal notice, privacy, technology). The home page, the résumé
//! and the projects stay in the main bundle, so their first visit never
//! waits for a chunk. Each becomes its own WebAssembly chunk: every build of
//! the browser side needs `cargo leptos … --split`, in development too, since
//! without it the bundle keeps the chunks' placeholder imports and never
//! starts.

use leptos::prelude::*;
use leptos_router::{LazyRoute, lazy_route};

use super::pages::{
    AboutPage, AccountPage, AdminArticlesPage, AdminAvailabilityPage, AdminCaseStudiesPage,
    AdminCataloguePage, AdminClientsPage, AdminCommentsPage, AdminJournalPage, AdminPagesPage,
    AdminPostsPage, AdminProfilePage, AdminProjectPage, AdminQuotesPage, AdminReadingPage,
    AdminRequestsPage, AdminTopicsPage, AdminWorkshopsPage, ArticleEditorPage, ArticlePage,
    ArticlesPage, CaseStudyEditorPage, ClientProjectPage, ClientSpacePage, ContactPage,
    DashboardPage, InvitationsPage, JoinPage, LegalPage, MethodPage, PageEditorPage,
    PresentationEditorPage, PresentationPage, PresentationsPage, PrivacyPage, ReadingPage,
    ServicesPage, SetUpPage, SignInPage, TechnologyPage, TestimonialPage, TestimonialsPage,
    WorkshopPage, WorkshopsPage,
};

/// A route that loads `$page` on demand. The page fetches its own data.
macro_rules! lazy_page {
    ($(#[$doc:meta])* $route:ident => $page:ident) => {
        $(#[$doc])*
        #[derive(Debug)]
        pub(crate) struct $route;

        #[lazy_route]
        impl LazyRoute for $route {
            fn data() -> Self {
                Self
            }

            fn view(_this: Self) -> AnyView {
                view! { <$page /> }.into_any()
            }
        }
    };
}

lazy_page!(
    /// `/{lang}/testimonials`.
    TestimonialsRoute => TestimonialsPage
);
lazy_page!(
    /// `/{lang}/testimonials/{id}`.
    TestimonialRoute => TestimonialPage
);
lazy_page!(
    /// `/{lang}/sign-in`.
    SignInRoute => SignInPage
);
lazy_page!(
    /// `/{lang}/setup`.
    SetUpRoute => SetUpPage
);
lazy_page!(
    /// `/{lang}/admin/comments`.
    AdminCommentsRoute => AdminCommentsPage
);
lazy_page!(
    /// `/{lang}/admin`, the owner's dashboard.
    DashboardRoute => DashboardPage
);
lazy_page!(
    /// `/{lang}/account`.
    AccountRoute => AccountPage
);
lazy_page!(
    /// `/{lang}/admin/availability`.
    AvailabilityRoute => AdminAvailabilityPage
);
lazy_page!(
    /// `/{lang}/admin/presentations`.
    PresentationsRoute => PresentationsPage
);
lazy_page!(
    /// `/{lang}/admin/invitations`.
    InvitationsRoute => InvitationsPage
);
lazy_page!(
    /// `/{lang}/admin/presentations/{id}`.
    PresentationEditorRoute => PresentationEditorPage
);
lazy_page!(
    /// `/{lang}/admin/articles`.
    AdminArticlesRoute => AdminArticlesPage
);
lazy_page!(
    /// `/{lang}/admin/case-studies`.
    AdminCaseStudiesRoute => AdminCaseStudiesPage
);
lazy_page!(
    /// `/{lang}/admin/case-studies/{slug}`, the text of a case study in the
    /// block editor.
    CaseStudyEditorRoute => CaseStudyEditorPage
);
lazy_page!(
    /// `/{lang}/admin/journal`, who changed what, and when.
    AdminJournalRoute => AdminJournalPage
);
lazy_page!(
    /// `/{lang}/admin/topics`.
    AdminTopicsRoute => AdminTopicsPage
);
lazy_page!(
    /// `/{lang}/admin/articles/{id}`, the block editor.
    ArticleEditorRoute => ArticleEditorPage
);
lazy_page!(
    /// `/{lang}/presentation/{id}`, read by an invited recruiter.
    PresentationRoute => PresentationPage
);
lazy_page!(
    /// `/{lang}/articles`, filtered by `?topic=…`.
    ArticlesRoute => ArticlesPage
);
lazy_page!(
    /// `/{lang}/articles/{slug}`.
    ArticleRoute => ArticlePage
);
lazy_page!(
    /// `/{lang}/workshops`, filtered by `?topic=…`.
    WorkshopsRoute => WorkshopsPage
);
lazy_page!(
    /// `/{lang}/workshops/{slug}`.
    WorkshopRoute => WorkshopPage
);
lazy_page!(
    /// `/{lang}/admin/workshops`.
    AdminWorkshopsRoute => AdminWorkshopsPage
);
lazy_page!(
    /// `/{lang}/method`.
    MethodRoute => MethodPage
);
lazy_page!(
    /// `/{lang}/reading`.
    ReadingRoute => ReadingPage
);
lazy_page!(
    /// `/{lang}/legal`.
    LegalRoute => LegalPage
);
lazy_page!(
    /// `/{lang}/privacy`.
    PrivacyRoute => PrivacyPage
);
lazy_page!(
    /// `/{lang}/technologies/{slug}`.
    TechnologyRoute => TechnologyPage
);
lazy_page!(
    /// `/{lang}/about`.
    AboutRoute => AboutPage
);
lazy_page!(
    /// `/{lang}/services`.
    ServicesRoute => ServicesPage
);
lazy_page!(
    /// `/{lang}/admin/catalogue`.
    AdminCatalogueRoute => AdminCataloguePage
);
lazy_page!(
    /// `/{lang}/admin/profile`.
    AdminProfileRoute => AdminProfilePage
);
lazy_page!(
    /// `/{lang}/admin/quotes`.
    AdminQuotesRoute => AdminQuotesPage
);
lazy_page!(
    /// `/{lang}/admin/reading`.
    AdminReadingRoute => AdminReadingPage
);
lazy_page!(
    /// `/{lang}/admin/posts`.
    AdminPostsRoute => AdminPostsPage
);
lazy_page!(
    /// `/{lang}/admin/pages`.
    AdminPagesRoute => AdminPagesPage
);
lazy_page!(
    /// `/{lang}/admin/pages/{name}`.
    PageEditorRoute => PageEditorPage
);
lazy_page!(
    /// `/{lang}/contact`.
    ContactRoute => ContactPage
);
lazy_page!(
    /// `/{lang}/join`.
    JoinRoute => JoinPage
);
lazy_page!(
    /// `/{lang}/client-space`.
    ClientSpaceRoute => ClientSpacePage
);
lazy_page!(
    /// `/{lang}/admin/requests`.
    AdminRequestsRoute => AdminRequestsPage
);
lazy_page!(
    /// `/{lang}/admin/clients`.
    AdminClientsRoute => AdminClientsPage
);
lazy_page!(
    /// `/{lang}/admin/clients/{id}`.
    AdminProjectRoute => AdminProjectPage
);
lazy_page!(
    /// `/{lang}/client-space/{id}`.
    ClientProjectRoute => ClientProjectPage
);
