//! Setting the site up: while it has no owner, the administration leads
//! here, and the first person to fill the sheet in becomes it, at the
//! identity provider too. Once there is an owner, the page leads to signing
//! in.
//!
//! The whole screen is the drawing board ([`board`]): the sheet with the form
//! in four steps, one on screen at a time, and tracing paper where the setup
//! is drawn while the steps are filled in, then sent, over the bill of parts
//! that reads back what was typed.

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
mod stepper;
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

// How long typing must pause before a search or a layout is asked for.
pub(super) use crate::shared::components::TYPING_PAUSE_MS as DEBOUNCE_MS;

/// The country the phone is dialled in until another is picked.
pub(super) const DEFAULT_REGION: (&str, u16, &str) = ("CM", 237, "🇨🇲");

/// How many steps the sheet has: you, reaching you, where, access.
pub(super) const STEPS: usize = 4;

/// The shortest password the site accepts.
pub(super) const MIN_PASSWORD: usize = 12;

/// The setup page, or the way to signing in once the site has its owner.
///
/// A transition rather than a suspense: the board searches places and lays
/// numbers out with resources of its own, and a suspense would take the
/// whole page down and up again each time one of them reloads.
#[component]
pub(crate) fn SetUpPage() -> impl IntoView {
    let owner = use_owner();
    let i18n = use_i18n();

    view! {
        <Transition>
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
        </Transition>
    }
}
