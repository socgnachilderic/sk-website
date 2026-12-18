use leptos::prelude::*;

use crate::app::layout::{PUBLIC_EMAIL, mail_to};
use crate::i18n::{Locale, td_string, use_i18n};

/// Why a presentation cannot be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Notice {
    Expired,
    Revoked,
    /// Nothing at this address for this account: whether something exists
    /// is not told.
    NotFound,
}

impl Notice {
    fn heading(self, locale: Locale) -> &'static str {
        match self {
            Self::Expired => td_string!(locale, presentation.expired_heading),
            Self::Revoked => td_string!(locale, presentation.revoked_heading),
            Self::NotFound => td_string!(locale, presentation.not_found_heading),
        }
    }

    fn body(self, locale: Locale, owner: &str) -> String {
        match self {
            Self::Expired => td_string!(locale, presentation.expired_body, name = owner),
            Self::Revoked => td_string!(locale, presentation.revoked_body, name = owner),
            Self::NotFound => td_string!(locale, presentation.not_found_body, name = owner),
        }
    }
}

/// A clear word instead of an empty page: why the presentation cannot be
/// read, and how to reach the owner again.
#[component]
pub(super) fn AccessNotice(notice: Notice, owner: String) -> impl IntoView {
    let i18n = use_i18n();
    let label = owner.clone();
    view! {
        <section class="access-notice">
            <h1>{move || notice.heading(i18n.get_locale())}</h1>
            <p>{move || notice.body(i18n.get_locale(), &owner)}</p>
            <a class="btn" href=mail_to()>
                {move || td_string!(i18n.get_locale(), presentation.contact, name = &label).to_string()}
            </a>
            <p class="access-notice-address">{PUBLIC_EMAIL}</p>
        </section>
    }
}
