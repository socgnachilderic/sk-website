//! A recruiter signs in again with a link sent to the address that
//! received their invitation: they never have a password.

use icondata_lu::LuMail;
use leptos::html::Input;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_icons::Icon;

use crate::features::invitations::send_sign_in_link;
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::error::{AppError, Refusal};
use crate::shared::hydration::use_hydrated;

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

/// What came of a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Sent,
    Invalid,
    Failed,
}

/// The way back for a recruiter: a sign-in link by email. Open when the
/// page was reached from a link that no longer works.
#[component]
pub(super) fn LinkRequestForm(entry: Option<Entry>) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let email = NodeRef::<Input>::new();
    let pending = RwSignal::new(false);
    let outcome = RwSignal::new(None::<Outcome>);
    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let typed = email
            .get_untracked()
            .map(|input| input.value())
            .unwrap_or_default();
        pending.set(true);
        outcome.set(None);
        spawn_local(async move {
            let result = send_sign_in_link(typed).await;
            pending.set(false);
            outcome.set(Some(match result {
                Ok(()) => Outcome::Sent,
                Err(AppError::Refused(Refusal::InvalidEmail)) => Outcome::Invalid,
                Err(_) => Outcome::Failed,
            }));
        });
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
            <form on:submit=submit>
                <label for="link-email">{move || t_string!(i18n, sign_in.link_request.email)}</label>
                <input
                    id="link-email"
                    name="email"
                    type="email"
                    node_ref=email
                    required
                    autocomplete="email"
                    spellcheck="false"
                />
                <button class="btn btn-ghost" type="submit" disabled=move || pending.get() || !hydrated.get()>
                    {move || t_string!(i18n, sign_in.link_request.send)}
                </button>
            </form>
            <p class="done" role="status">
                {move || (outcome.get() == Some(Outcome::Sent)).then(|| t_string!(i18n, sign_in.link_request.sent))}
            </p>
            <p class="failure" role="alert">
                {move || match outcome.get() {
                    Some(Outcome::Invalid) => Some(t_string!(i18n, sign_in.link_request.invalid)),
                    Some(Outcome::Failed) => Some(t_string!(i18n, sign_in.link_request.failed)),
                    _ => None,
                }}
            </p>
        </details>
    }
}
