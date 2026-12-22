//! A recruiter signs in again with a link sent to the address that
//! received their invitation: they never have a password.

use icondata_lu::LuMail;
use leptos::prelude::*;
use leptos_icons::Icon;

use crate::features::invitations::SendSignInLink;
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::error::{AppError, Refusal};

/// Why the sign-in page was opened from a recruiter's link, from its
/// `entry` parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Entry {
    /// Opened to ask for a link.
    Ask,
    Expired,
    Used,
    Unknown,
}

impl Entry {
    pub(super) fn parse(value: &str) -> Option<Self> {
        match value {
            "ask" => Some(Self::Ask),
            "expired" => Some(Self::Expired),
            "used" => Some(Self::Used),
            "unknown" => Some(Self::Unknown),
            _ => None,
        }
    }

    fn message(self, locale: Locale) -> Option<&'static str> {
        match self {
            Self::Ask => None,
            Self::Expired => Some(td_string!(locale, sign_in.link_request.expired)),
            Self::Used => Some(td_string!(locale, sign_in.link_request.used)),
            Self::Unknown => Some(td_string!(locale, sign_in.link_request.unknown)),
        }
    }
}

/// The way back for a recruiter: a sign-in link by email. Open when the
/// page was reached from a link that no longer works.
#[component]
pub(super) fn LinkRequestForm(entry: Option<Entry>) -> impl IntoView {
    let i18n = use_i18n();
    let request = ServerAction::<SendSignInLink>::new();
    let sent = move || {
        request
            .value()
            .with(|result| matches!(result, Some(Ok(()))))
    };
    let failure = move || {
        request.value().with(|result| match result {
            Some(Err(AppError::Refused(Refusal::InvalidEmail))) => {
                Some(t_string!(i18n, sign_in.link_request.invalid))
            }
            Some(Err(_)) => Some(t_string!(i18n, sign_in.link_request.failed)),
            _ => None,
        })
    };

    view! {
        <details class="recovery link-request" open=entry.is_some()>
            <summary>
                <span class="method-icon" aria-hidden="true">
                    <Icon icon=LuMail />
                </span>
                {move || t_string!(i18n, sign_in.link_request.heading)}
            </summary>
            {entry.and_then(|entry| entry.message(i18n.get_locale_untracked())).map(|_| view! {
                <p class="failure" role="alert">
                    {move || entry.and_then(|entry| entry.message(i18n.get_locale()))}
                </p>
            })}
            <p class="hint">{move || t_string!(i18n, sign_in.link_request.body)}</p>
            <ActionForm action=request>
                <label for="link-email">{move || t_string!(i18n, sign_in.link_request.email)}</label>
                <input
                    id="link-email"
                    name="email"
                    type="email"
                    required
                    autocomplete="email"
                    spellcheck="false"
                />
                <button class="btn btn-ghost" type="submit" disabled=move || request.pending().get()>
                    {move || t_string!(i18n, sign_in.link_request.send)}
                </button>
            </ActionForm>
            <p class="done" role="status">
                {move || sent().then(|| t_string!(i18n, sign_in.link_request.sent))}
            </p>
            <p class="failure" role="alert">{failure}</p>
        </details>
    }
}
