//! Pages whose code the browser downloads only when it opens them: the
//! sign-in, the account, the administration and the recruiter's
//! presentation. A visitor reading the home page, the résumé or the
//! projects never loads them. Built with `cargo leptos … --split`, each
//! becomes its own WebAssembly chunk; without it, they stay in the main
//! bundle and behave the same.

use leptos::prelude::*;
use leptos_router::{LazyRoute, lazy_route};

use super::pages::{
    AccountPage, AdminAvailabilityPage, PresentationEditorPage, PresentationPage,
    PresentationsPage, SetUpPage, SignInPage,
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
    /// `/{lang}/admin/auth/sign-in`.
    SignInRoute => SignInPage
);
lazy_page!(
    /// `/{lang}/admin/auth/setup`.
    SetUpRoute => SetUpPage
);
lazy_page!(
    /// `/{lang}/admin/account`.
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
    /// `/{lang}/admin/presentations/{id}`.
    PresentationEditorRoute => PresentationEditorPage
);
lazy_page!(
    /// `/{lang}/presentation/{id}`, read by an invited recruiter.
    PresentationRoute => PresentationPage
);
