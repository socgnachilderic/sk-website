use leptos::prelude::*;
use leptos_meta::{HashedStylesheet, MetaTags, provide_meta_context};
use leptos_router::components::{Route, Router, Routes};
use leptos_router::{SsrMode, path};

use super::pages::{HomePage, NotFoundPage};
use crate::features::profile::provide_owner;
use crate::shared::i18n::LanguageScope;

/// Sets the theme before the first paint, so a dark page never flashes light:
/// the visitor's stored choice, else the system preference.
const THEME_SCRIPT: &str = r#"let t;try{t=localStorage.getItem("theme")}catch(e){}document.documentElement.dataset.theme=t==="dark"||t==="light"?t:matchMedia("(prefers-color-scheme: dark)").matches?"dark":"light""#;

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
                <script inner_html=THEME_SCRIPT></script>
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
#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    provide_owner();

    view! {
        <Router>
            <LanguageScope>
                <Routes fallback=NotFoundPage>
                    <Route path=path!("/fr") view=HomePage ssr=SsrMode::Async />
                    <Route path=path!("/en") view=HomePage ssr=SsrMode::Async />
                </Routes>
            </LanguageScope>
        </Router>
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use leptos_axum::generate_route_list;

    use super::App;
    use crate::app::routes::Page;
    use crate::shared::i18n::Lang;

    #[test]
    fn the_router_serves_every_address_of_the_route_table() {
        let routed: Vec<String> = generate_route_list(App)
            .iter()
            .map(|route| route.path().to_owned())
            .collect();
        for page in Page::ALL {
            for lang in Lang::ALL {
                assert!(
                    routed.iter().any(|path| path == page.path(lang)),
                    "{page:?} in {lang:?}"
                );
            }
        }
        assert_eq!(
            routed.len(),
            Page::ALL.len() * Lang::ALL.len(),
            "{routed:?}"
        );
    }
}
