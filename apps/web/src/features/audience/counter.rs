#[cfg(any(feature = "hydrate", test))]
use crate::app::routes::{Page, in_workshop};
use leptos::prelude::*;

/// Counts each page the reader opens, once the page runs in the browser
/// (robots that run no script are left out from the start). The first page
/// names the referrer's host, the next ones say they come from the site.
/// The server decides what is counted.
#[component]
pub(crate) fn TrafficCounter() -> impl IntoView {
    #[cfg(feature = "hydrate")]
    {
        use leptos::task::spawn_local;
        use leptos_router::hooks::use_location;

        use super::api::count_page_view;

        let location = use_location();
        Effect::new(move |previous: Option<String>| {
            let path = location.pathname.get();

            if previous.as_deref() == Some(path.as_str()) || is_private(&path) {
                return path;
            }

            let within_site = previous.is_some();
            let referrer = if within_site { None } else { referrer_host() };
            let counted = path.clone();
            spawn_local(async move {
                // A page left uncounted changes nothing for the reader.
                let _ = count_page_view(counted, within_site, referrer).await;
            });
            path
        });
    }
}

/// The workshop, signing in, the account and a recruiter's presentation are
/// never counted: they are not even reported.
#[cfg(any(feature = "hydrate", test))]
fn is_private(path: &str) -> bool {
    let rest = path.trim_start_matches('/');
    let rest = rest.split_once('/').map_or("", |(_, rest)| rest);
    let private = [Page::SignIn, Page::SetUp, Page::Account].map(Page::segments);
    in_workshop(rest)
        || private.contains(&rest)
        || rest.starts_with("presentation/")
        || path.starts_with("/auth/")
}

/// The host of the page that led here, if another one did.
#[cfg(feature = "hydrate")]
fn referrer_host() -> Option<String> {
    let referrer = document().referrer();
    host_of(&referrer)
}

#[cfg(any(feature = "hydrate", test))]
fn host_of(address: &str) -> Option<String> {
    let (_, rest) = address.split_once("://")?;
    let host = rest.split(['/', '?', '#']).next()?.rsplit('@').next()?;
    let host = host.split(':').next()?;
    (!host.is_empty()).then(|| host.to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_host_of_a_referrer_leaves_the_browser() {
        assert_eq!(
            host_of("https://www.Google.fr/search?q=x").as_deref(),
            Some("www.google.fr")
        );
        assert_eq!(
            host_of("https://lnkd.in:443/abc").as_deref(),
            Some("lnkd.in")
        );
        assert_eq!(host_of(""), None);
        assert_eq!(host_of("about:blank"), None);
    }

    #[test]
    fn private_pages_are_not_reported() {
        assert!(is_private("/fr/admin"));
        assert!(is_private("/en/admin/presentations/x"));
        assert!(is_private("/fr/sign-in"));
        assert!(is_private("/fr/account"));
        assert!(is_private("/fr/presentation/abc"));
        assert!(is_private("/auth/link/secret"));
        assert!(!is_private("/fr/projects"));
        assert!(!is_private("/fr"));
    }
}
