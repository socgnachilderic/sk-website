use leptos::prelude::*;
use leptos_meta::{HashedStylesheet, MetaTags, provide_meta_context};
use leptos_router::components::{ParentRoute, Route, Router, Routes};
use leptos_router::{Lazy, SsrMode, path};

use super::layout::LanguageShell;
use super::lazy_pages::{
    AboutRoute, AccountRoute, AdminArticlesRoute, AdminCaseStudiesRoute, AdminCatalogueRoute,
    AdminClientsRoute, AdminCommentsRoute, AdminJournalRoute, AdminPagesRoute, AdminPostsRoute,
    AdminProfileRoute, AdminProjectRoute, AdminQuotesRoute, AdminReadingRoute, AdminRequestsRoute,
    AdminTopicsRoute, AdminWorkshopsRoute, ArticleEditorRoute, ArticleRoute, ArticlesRoute,
    AvailabilityRoute, CaseStudyEditorRoute, ClientProjectRoute, ClientSpaceRoute, ContactRoute,
    DashboardRoute, InvitationsRoute, JoinRoute, LegalRoute, MethodRoute, PageEditorRoute,
    PresentationEditorRoute, PresentationRoute, PresentationsRoute, PrivacyRoute, ReadingRoute,
    ServicesRoute, SetUpRoute, SignInRoute, TechnologyRoute, TestimonialRoute, TestimonialsRoute,
    WorkshopRoute, WorkshopsRoute,
};
use super::pages::{CaseStudyPage, HomePage, NotFoundPage, ProjectsPage, ResumePage};
use crate::features::profile::provide_owner;
use crate::features::site_pages::SiteCopy;
use crate::i18n::{I18nContextProvider, Locale};

/// Runs before the first paint:
/// - sets the theme, so a dark page never flashes light: the visitor's stored
///   choice, else the system preference;
/// - restores the administration's sidebar, folded into a rail or open, as
///   the owner left it, else folded on a screen narrower than 1180px;
/// - on the first home page of a session (the only address of one segment,
///   its language), unless motion is reduced, asks the stylesheet for the
///   prologue (event-storming notes folding into the
///   circuit).
pub(super) const HEAD_SCRIPT: &str = r#"const r=document.documentElement;let t;try{t=localStorage.getItem("theme")}catch(e){}r.dataset.theme=t==="dark"||t==="light"?t:matchMedia("(prefers-color-scheme: dark)").matches?"dark":"light";let s=null;try{s=localStorage.getItem("side")}catch(e){}r.dataset.side=s==="rail"||s==="full"?s:matchMedia("(max-width: 1180px)").matches?"rail":"full";try{if(/^\/[^/]+\/?$/.test(location.pathname)&&!sessionStorage.getItem("built")&&!matchMedia("(prefers-reduced-motion: reduce)").matches){sessionStorage.setItem("built","1");r.classList.add("prologue")}}catch(e){}"#;

/// Fonts of the first screen, fetched before the stylesheet asks for them.
const PRELOADED_FONTS: [&str; 2] = [
    "/fonts/familjen-grotesk-latin.woff2",
    "/fonts/albert-sans-latin.woff2",
];

/// The HTML document rendered by the server around the application.
pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html>
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <meta name="color-scheme" content="light dark" />
                <script inner_html=HEAD_SCRIPT></script>
                {PRELOADED_FONTS
                    .map(|font| {
                        view! { <link rel="preload" href=font r#as="font" r#type="font/woff2" crossorigin="" /> }
                    })}
                <HashedStylesheet options=options.clone() id="leptos" />
                <link rel="icon" href="/favicon.svg" r#type="image/svg+xml" />
                <link rel="apple-touch-icon" href="/apple-touch-icon.png" />
                <AutoReload options=options.clone() />
                <HydrationScripts options />
                <MetaTags />
            </head>
            <body>
                <App />
            </body>
        </html>
    }
}

/// Every page sits under its language, the `:lang` parameter that
/// [`LanguageShell`] turns into the locale; each is declared once. The
/// segments repeat the route table (`routes.rs`), which a test keeps in step.
#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    provide_owner();
    SiteCopy::provide();

    // Pages wait for their data before they show: meanwhile, a line says so.
    let (loading, set_loading) = signal(false);

    view! {
        <Router set_is_routing=set_loading>
            <I18nContextProvider cookie_name=Locale::COOKIE cookie_options=Locale::cookie_options()>
                <Routes fallback=NotFoundPage transition=true>
                    <ParentRoute
                        path=path!("/:lang")
                        view=move || view! { <LanguageShell loading /> }
                        ssr=SsrMode::Async
                    >
                    <Route path=path!("") view=HomePage ssr=SsrMode::Async />
                    <Route path=path!("projects") view=ProjectsPage ssr=SsrMode::Async />
                    <Route path=path!("resume") view=ResumePage ssr=SsrMode::Async />
                    <Route path=path!("articles") view={Lazy::<ArticlesRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("workshops") view={Lazy::<WorkshopsRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("method") view={Lazy::<MethodRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("reading") view={Lazy::<ReadingRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("about") view={Lazy::<AboutRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("services") view={Lazy::<ServicesRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("testimonials") view={Lazy::<TestimonialsRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("testimonials/:slug") view={Lazy::<TestimonialRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("contact") view={Lazy::<ContactRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("join") view={Lazy::<JoinRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("client-space") view={Lazy::<ClientSpaceRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("client-space/:slug") view={Lazy::<ClientProjectRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("legal") view={Lazy::<LegalRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("privacy") view={Lazy::<PrivacyRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("projects/:slug") view=CaseStudyPage ssr=SsrMode::Async />
                    <Route path=path!("technologies/:slug") view={Lazy::<TechnologyRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("articles/:slug") view={Lazy::<ArticleRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("workshops/:slug") view={Lazy::<WorkshopRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("presentation/:slug") view={Lazy::<PresentationRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("admin") view={Lazy::<DashboardRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("sign-in") view={Lazy::<SignInRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("setup") view={Lazy::<SetUpRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("account") view={Lazy::<AccountRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("admin/availability") view={Lazy::<AvailabilityRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("admin/articles") view={Lazy::<AdminArticlesRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("admin/workshops") view={Lazy::<AdminWorkshopsRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("admin/articles/:slug") view={Lazy::<ArticleEditorRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("admin/topics") view={Lazy::<AdminTopicsRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("admin/case-studies") view={Lazy::<AdminCaseStudiesRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("admin/case-studies/:slug") view={Lazy::<CaseStudyEditorRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("admin/catalogue") view={Lazy::<AdminCatalogueRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("admin/profile") view={Lazy::<AdminProfileRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("admin/quotes") view={Lazy::<AdminQuotesRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("admin/reading") view={Lazy::<AdminReadingRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("admin/posts") view={Lazy::<AdminPostsRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("admin/pages") view={Lazy::<AdminPagesRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("admin/pages/:slug") view={Lazy::<PageEditorRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("admin/requests") view={Lazy::<AdminRequestsRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("admin/clients") view={Lazy::<AdminClientsRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("admin/comments") view={Lazy::<AdminCommentsRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("admin/clients/:slug") view={Lazy::<AdminProjectRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("admin/journal") view={Lazy::<AdminJournalRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("admin/presentations") view={Lazy::<PresentationsRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("admin/presentations/:slug") view={Lazy::<PresentationEditorRoute>::new()} ssr=SsrMode::Async />
                    <Route path=path!("admin/invitations") view={Lazy::<InvitationsRoute>::new()} ssr=SsrMode::Async />
                    // Any other address, told in the language it asks for.
                    <Route path=path!("*unknown") view=NotFoundPage ssr=SsrMode::Async />
                    </ParentRoute>
                </Routes>
            </I18nContextProvider>
        </Router>
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use leptos_axum::generate_route_list;

    use super::App;
    use crate::app::routes::{Detail, Page};

    #[test]
    fn the_router_serves_every_address_of_the_route_table() {
        let routed: Vec<String> = generate_route_list(App)
            .iter()
            .map(|route| route.path().to_owned())
            .collect();
        let under_language = |segments: &str| {
            if segments.is_empty() {
                "/{lang}".to_owned()
            } else {
                format!("/{{lang}}/{segments}")
            }
        };
        let expected: Vec<String> = Page::ALL
            .map(|page| under_language(page.segments()))
            .into_iter()
            .chain(
                Detail::ALL.map(|detail| under_language(&format!("{}/{{slug}}", detail.section()))),
            )
            .chain([under_language("{*unknown}")])
            .collect();

        for address in &expected {
            assert!(routed.contains(address), "{address}: {routed:?}");
        }

        assert_eq!(routed.len(), expected.len(), "{routed:?}");
    }
}
