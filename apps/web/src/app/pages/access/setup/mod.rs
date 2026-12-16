//! Setting the site up: while it has no owner, the administration leads
//! here, and the first person to fill the sheet in becomes it, at the
//! identity provider too. Once there is an owner, the page leads to signing
//! in.
//!
//! The whole screen is the drawing board ([`board`]): the sheet with the form
//! in four numbered groups, and tracing paper where the setup is drawn while
//! the groups are filled in, then sent.

mod bill;
mod board;
mod choices;
mod city;
mod contact;
mod country;
mod dial;
mod field;
mod focus;
mod group;
mod password;
mod phone;
mod place;
mod sheet;
mod submit;
mod top;
mod you;

use leptos::prelude::*;
use leptos_router::components::Redirect;

use crate::app::pages::UnavailablePage;
use crate::app::routes::Page;
use crate::features::profile::use_owner;
use crate::i18n::use_i18n;
use board::SetUpBoard;

/// How long typing must pause before a search or a layout is asked for.
pub(super) const DEBOUNCE_MS: f64 = 220.0;

/// The country the phone is dialled in until another is picked.
pub(super) const DEFAULT_REGION: (&str, u16, &str) = ("CM", 237, "🇨🇲");

/// The shortest password the site accepts.
pub(super) const MIN_PASSWORD: usize = 12;

/// The setup page, or the way to signing in once the site has its owner.
#[component]
pub(crate) fn SetUpPage() -> impl IntoView {
    let owner = use_owner();
    let i18n = use_i18n();

    view! {
        <Suspense>
            {move || Suspend::new(async move {
                match owner.await {
                    Ok(None) => view! { <SetUpBoard /> }.into_any(),
                    Ok(Some(_)) => {
                        let sign_in = Page::SignIn.path(i18n.get_locale_untracked());
                        view! { <Redirect path=sign_in /> }.into_any()
                    }
                    Err(_) => view! { <UnavailablePage /> }.into_any(),
                }
            })}
        </Suspense>
    }
}
