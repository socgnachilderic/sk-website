use leptos::prelude::*;
use leptos_meta::{HashedStylesheet, MetaTags, provide_meta_context};
use leptos_router::components::{Route, Router, Routes};
use leptos_router::{Lazy, SsrMode, path};

use super::layout::{DraftingAids, RouteProgress};
use super::lazy_pages::{
    AccountRoute, AdminArticlesRoute, AdminCaseStudiesRoute, AdminJournalRoute, AdminTopicsRoute,
    ArticleEditorRoute, ArticleRoute, ArticlesRoute, AvailabilityRoute, CaseStudyEditorRoute,
    DashboardRoute, InvitationsRoute, LegalRoute, MethodRoute, PresentationEditorRoute,
    PresentationRoute, PresentationsRoute, PrivacyRoute, ReadingRoute, SetUpRoute, SignInRoute,
    TechnologyRoute,
};
use super::pages::{CaseStudyPage, HomePage, NotFoundPage, ProjectsPage, ResumePage};
use crate::features::audience::TrafficCounter;
use crate::features::profile::provide_owner;
use crate::shared::i18n::LanguageScope;

/// Runs before the first paint:
/// - sets the theme, so a dark page never flashes light: the visitor's stored
///   choice, else the system preference;
/// - restores the administration's sidebar, folded into a rail or open, as
///   the owner left it, else folded on a screen narrower than 1180px;
/// - on the first home page of a session, unless motion is reduced, asks the
///   stylesheet for the prologue (event-storming notes folding into the
///   circuit).
const HEAD_SCRIPT: &str = r#"const r=document.documentElement;let t;try{t=localStorage.getItem("theme")}catch(e){}r.dataset.theme=t==="dark"||t==="light"?t:matchMedia("(prefers-color-scheme: dark)").matches?"dark":"light";let s=null;try{s=localStorage.getItem("side")}catch(e){}r.dataset.side=s==="rail"||s==="full"?s:matchMedia("(max-width: 1180px)").matches?"rail":"full";try{if(/^\/(fr|en)\/?$/.test(location.pathname)&&!sessionStorage.getItem("built")&&!matchMedia("(prefers-reduced-motion: reduce)").matches){sessionStorage.setItem("built","1");r.classList.add("prologue")}}catch(e){}"#;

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

/// Every page exists once per language. The addresses repeat the route table
/// (`routes.rs`), which a test keeps in step.
#[allow(
    clippy::too_many_lines,
    reason = "the route table: two lines per page, read as one list"
)]
#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    provide_owner();

    // Pages wait for their data before they show: meanwhile, a line says so.
    let (loading, set_loading) = signal(false);

    view! {
        <Router set_is_routing=set_loading>
            <LanguageScope>
                <RouteProgress loading />
                <TrafficCounter />
                <DraftingAids>
                    <Routes fallback=NotFoundPage transition=true>
                        <Route path=path!("/fr") view=HomePage ssr=SsrMode::Async />
                        <Route path=path!("/en") view=HomePage ssr=SsrMode::Async />
                        <Route path=path!("/fr/projects") view=ProjectsPage ssr=SsrMode::Async />
                        <Route path=path!("/en/projects") view=ProjectsPage ssr=SsrMode::Async />
                        <Route path=path!("/fr/resume") view=ResumePage ssr=SsrMode::Async />
                        <Route path=path!("/en/resume") view=ResumePage ssr=SsrMode::Async />
                        <Route path=path!("/fr/articles") view={Lazy::<ArticlesRoute>::new()} ssr=SsrMode::Async />
                        <Route path=path!("/en/articles") view={Lazy::<ArticlesRoute>::new()} ssr=SsrMode::Async />
                        <Route path=path!("/fr/method") view={Lazy::<MethodRoute>::new()} ssr=SsrMode::Async />
                        <Route path=path!("/en/method") view={Lazy::<MethodRoute>::new()} ssr=SsrMode::Async />
                        <Route path=path!("/fr/reading") view={Lazy::<ReadingRoute>::new()} ssr=SsrMode::Async />
                        <Route path=path!("/en/reading") view={Lazy::<ReadingRoute>::new()} ssr=SsrMode::Async />
                        <Route path=path!("/fr/legal") view={Lazy::<LegalRoute>::new()} ssr=SsrMode::Async />
                        <Route path=path!("/en/legal") view={Lazy::<LegalRoute>::new()} ssr=SsrMode::Async />
                        <Route path=path!("/fr/privacy") view={Lazy::<PrivacyRoute>::new()} ssr=SsrMode::Async />
                        <Route path=path!("/en/privacy") view={Lazy::<PrivacyRoute>::new()} ssr=SsrMode::Async />
                        <Route
                            path=path!("/fr/projects/:slug")
                            view=CaseStudyPage
                            ssr=SsrMode::Async
                        />
                        <Route
                            path=path!("/en/projects/:slug")
                            view=CaseStudyPage
                            ssr=SsrMode::Async
                        />
                        <Route
                            path=path!("/fr/technologies/:slug")
                            view={Lazy::<TechnologyRoute>::new()}
                            ssr=SsrMode::Async
                        />
                        <Route
                            path=path!("/en/technologies/:slug")
                            view={Lazy::<TechnologyRoute>::new()}
                            ssr=SsrMode::Async
                        />
                        <Route
                            path=path!("/fr/articles/:slug")
                            view={Lazy::<ArticleRoute>::new()}
                            ssr=SsrMode::Async
                        />
                        <Route
                            path=path!("/en/articles/:slug")
                            view={Lazy::<ArticleRoute>::new()}
                            ssr=SsrMode::Async
                        />
                        <Route
                            path=path!("/fr/presentation/:slug")
                            view={Lazy::<PresentationRoute>::new()}
                            ssr=SsrMode::Async
                        />
                        <Route
                            path=path!("/en/presentation/:slug")
                            view={Lazy::<PresentationRoute>::new()}
                            ssr=SsrMode::Async
                        />
                        <Route path=path!("/fr/admin") view={Lazy::<DashboardRoute>::new()} ssr=SsrMode::Async />
                        <Route path=path!("/en/admin") view={Lazy::<DashboardRoute>::new()} ssr=SsrMode::Async />
                        <Route
                            path=path!("/fr/admin/auth/sign-in")
                            view={Lazy::<SignInRoute>::new()}
                            ssr=SsrMode::Async
                        />
                        <Route
                            path=path!("/en/admin/auth/sign-in")
                            view={Lazy::<SignInRoute>::new()}
                            ssr=SsrMode::Async
                        />
                        <Route path=path!("/fr/admin/auth/setup") view={Lazy::<SetUpRoute>::new()} ssr=SsrMode::Async />
                        <Route path=path!("/en/admin/auth/setup") view={Lazy::<SetUpRoute>::new()} ssr=SsrMode::Async />
                        <Route
                            path=path!("/fr/admin/articles")
                            view={Lazy::<AdminArticlesRoute>::new()}
                            ssr=SsrMode::Async
                        />
                        <Route
                            path=path!("/en/admin/articles")
                            view={Lazy::<AdminArticlesRoute>::new()}
                            ssr=SsrMode::Async
                        />
                        <Route
                            path=path!("/fr/admin/case-studies")
                            view={Lazy::<AdminCaseStudiesRoute>::new()}
                            ssr=SsrMode::Async
                        />
                        <Route
                            path=path!("/en/admin/case-studies")
                            view={Lazy::<AdminCaseStudiesRoute>::new()}
                            ssr=SsrMode::Async
                        />
                        <Route
                            path=path!("/fr/admin/case-studies/:slug")
                            view={Lazy::<CaseStudyEditorRoute>::new()}
                            ssr=SsrMode::Async
                        />
                        <Route
                            path=path!("/en/admin/case-studies/:slug")
                            view={Lazy::<CaseStudyEditorRoute>::new()}
                            ssr=SsrMode::Async
                        />
                        <Route
                            path=path!("/fr/admin/journal")
                            view={Lazy::<AdminJournalRoute>::new()}
                            ssr=SsrMode::Async
                        />
                        <Route
                            path=path!("/en/admin/journal")
                            view={Lazy::<AdminJournalRoute>::new()}
                            ssr=SsrMode::Async
                        />
                        <Route
                            path=path!("/fr/admin/topics")
                            view={Lazy::<AdminTopicsRoute>::new()}
                            ssr=SsrMode::Async
                        />
                        <Route
                            path=path!("/en/admin/topics")
                            view={Lazy::<AdminTopicsRoute>::new()}
                            ssr=SsrMode::Async
                        />
                        <Route
                            path=path!("/fr/admin/articles/:slug")
                            view={Lazy::<ArticleEditorRoute>::new()}
                            ssr=SsrMode::Async
                        />
                        <Route
                            path=path!("/en/admin/articles/:slug")
                            view={Lazy::<ArticleEditorRoute>::new()}
                            ssr=SsrMode::Async
                        />
                        <Route path=path!("/fr/admin/account") view={Lazy::<AccountRoute>::new()} ssr=SsrMode::Async />
                        <Route path=path!("/en/admin/account") view={Lazy::<AccountRoute>::new()} ssr=SsrMode::Async />
                        <Route
                            path=path!("/fr/admin/availability")
                            view={Lazy::<AvailabilityRoute>::new()}
                            ssr=SsrMode::Async
                        />
                        <Route
                            path=path!("/en/admin/availability")
                            view={Lazy::<AvailabilityRoute>::new()}
                            ssr=SsrMode::Async
                        />
                        <Route
                            path=path!("/fr/admin/presentations")
                            view={Lazy::<PresentationsRoute>::new()}
                            ssr=SsrMode::Async
                        />
                        <Route
                            path=path!("/en/admin/presentations")
                            view={Lazy::<PresentationsRoute>::new()}
                            ssr=SsrMode::Async
                        />
                        <Route
                            path=path!("/fr/admin/invitations")
                            view={Lazy::<InvitationsRoute>::new()}
                            ssr=SsrMode::Async
                        />
                        <Route
                            path=path!("/en/admin/invitations")
                            view={Lazy::<InvitationsRoute>::new()}
                            ssr=SsrMode::Async
                        />
                        <Route
                            path=path!("/fr/admin/presentations/:slug")
                            view={Lazy::<PresentationEditorRoute>::new()}
                            ssr=SsrMode::Async
                        />
                        <Route
                            path=path!("/en/admin/presentations/:slug")
                            view={Lazy::<PresentationEditorRoute>::new()}
                            ssr=SsrMode::Async
                        />
                    </Routes>
                </DraftingAids>
            </LanguageScope>
        </Router>
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use leptos_axum::generate_route_list;

    use super::App;
    use crate::app::routes::{Detail, Page};
    use crate::i18n::Locale;

    #[test]
    fn the_router_serves_every_address_of_the_route_table() {
        let routed: Vec<String> = generate_route_list(App)
            .iter()
            .map(|route| route.path().to_owned())
            .collect();
        for lang in Locale::ALL {
            for page in Page::ALL {
                assert!(
                    routed.iter().any(|path| path == page.path(lang)),
                    "{page:?} in {lang:?}"
                );
            }
            for detail in Detail::ALL {
                assert!(
                    routed.iter().any(|path| path == detail.pattern(lang)),
                    "{detail:?} in {lang:?}: {routed:?}"
                );
            }
        }
        assert_eq!(
            routed.len(),
            (Page::ALL.len() + Detail::ALL.len()) * Locale::ALL.len(),
            "{routed:?}"
        );
    }
}
