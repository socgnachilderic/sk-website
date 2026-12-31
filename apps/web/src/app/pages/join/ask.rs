use leptos::prelude::*;

use super::Elsewhere;
use crate::app::routes::Page;
use crate::features::account::{AskToJoin, SocialAccount};
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::components::{Alert, Tone};

/// Why a sign-up came back here, from the `entry` parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Setback {
    Expired,
    Used,
    /// Given up at the provider, or no verified address there.
    Refused,
    /// The owner's account is not signed in to this way.
    Owner,
    Failed,
    /// The address is still to be proved: a link left for it.
    LinkSent,
}

impl Setback {
    pub(super) fn parse(entry: &str) -> Option<Self> {
        match entry {
            // Opened, but its cookie is gone.
            "ready" | "expired" => Some(Self::Expired),
            "used" => Some(Self::Used),
            "refused" => Some(Self::Refused),
            "owner" => Some(Self::Owner),
            "failed" => Some(Self::Failed),
            "sent" => Some(Self::LinkSent),
            _ => None,
        }
    }

    fn message(self, locale: Locale) -> &'static str {
        match self {
            Self::Expired => td_string!(locale, join.setback.expired),
            Self::Used => td_string!(locale, join.setback.used),
            Self::Refused => td_string!(locale, join.setback.refused),
            Self::Owner => td_string!(locale, join.setback.owner),
            Self::Failed => td_string!(locale, join.setback.failed),
            Self::LinkSent => td_string!(locale, join.setback.sent),
        }
    }
}

/// An address to prove, or an account held elsewhere.
#[component]
pub(super) fn AskForLink(accounts: Vec<SocialAccount>, setback: Option<Setback>) -> impl IntoView {
    let i18n = use_i18n();
    let request = ServerAction::<AskToJoin>::new();
    let sent = Signal::derive(move || {
        request
            .value()
            .with(|value| matches!(value, Some(Ok(()))))
            .then(|| t_string!(i18n, join.sent).to_owned())
    });
    let failure = Signal::derive(move || {
        request.value().with(|value| match value {
            Some(Err(error)) => Some(error.message(i18n.get_locale())),
            Some(Ok(())) => None,
            None => setback.map(|setback| setback.message(i18n.get_locale()).to_owned()),
        })
    });

    view! {
        <section class="access-notice client-door">
            <div class="door-told">
                <h1>{move || t_string!(i18n, join.heading)}</h1>
                <p>{move || t_string!(i18n, join.lead)}</p>
            </div>
            <div class="door-asks">
                <Elsewhere accounts />
                <ActionForm action=request attr:class="modal-form">
                    <input type="hidden" name="language" value=move || i18n.get_locale().to_string() />
                    <div class="field">
                        <label for="join-email">{move || t_string!(i18n, join.email)}</label>
                        <input
                            id="join-email"
                            name="email"
                            type="email"
                            required
                            maxlength="254"
                            autocomplete="email"
                            spellcheck="false"
                        />
                    </div>
                    <div class="actions">
                        <button class="btn" type="submit" disabled=move || request.pending().get()>
                            {move || t_string!(i18n, join.ask)}
                        </button>
                    </div>
                </ActionForm>
                <Alert tone=Tone::Success message=sent />
                <Alert message=failure />
                <p class="hint">
                    {move || t_string!(i18n, join.known)}
                    " "
                    <a class="pencil" href=move || Page::SignIn.path(i18n.get_locale())>
                        {move || t_string!(i18n, header.sign_in)}
                    </a>
                </p>
                <p class="hint">
                    {move || t_string!(i18n, join.privacy)}
                    " "
                    <a class="pencil" href=move || Page::Privacy.path(i18n.get_locale())>
                        {move || t_string!(i18n, join.privacy_link)}
                    </a>
                </p>
            </div>
        </section>
    }
}
